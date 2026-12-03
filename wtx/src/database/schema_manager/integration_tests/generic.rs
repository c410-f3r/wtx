use crate::{
  codec::{CodecController, Decode},
  collections::VectorUsize,
  database::{
    DbClient, Identifier, Record as _, Records as _,
    schema_manager::{
      Commands, DbMigration, MigrationStatus, SchemaManagement, UserMigrationGroup,
      integration_tests::AuxTestParams,
    },
  },
};
use alloc::string::String;
use core::fmt::Debug;
use std::path::Path;

pub(crate) async fn all_tables_returns_the_number_of_tables_of_the_default_schema<E>(
  (buffer_cmd, _, buffer_idents, _): (
    &mut String,
    &mut VectorUsize<DbMigration>,
    &mut VectorUsize<Identifier>,
    &mut VectorUsize<MigrationStatus>,
  ),
  c: &mut Commands<E>,
  aux: AuxTestParams,
) where
  E: SchemaManagement,
  <<E as DbClient>::Database as CodecController>::Error: Debug,
{
  c._executor_mut().execute_ignored("CREATE TABLE IF NOT EXISTS foo(id INT)").await.unwrap();
  c._executor_mut().table_names(buffer_cmd, buffer_idents, aux.default_schema).await.unwrap();
  assert_eq!(buffer_idents.len(), 1);
  buffer_idents.clear();
}

pub(crate) async fn repeatable_always_runs_on_every_migration<E>(
  (buffer_cmd, _, _, _): (
    &mut String,
    &mut VectorUsize<DbMigration>,
    &mut VectorUsize<Identifier>,
    &mut VectorUsize<MigrationStatus>,
  ),
  c: &mut Commands<E>,
  _: AuxTestParams,
) where
  E: SchemaManagement,
  for<'exec> u64: Decode<'exec, E::Database>,
  <E::Database as CodecController>::Error: Debug,
{
  let path = Path::new("../.test-utils/wtx.toml");
  c.migrate_from_toml_path(path).await.unwrap();
  let coffee_before = table_count(c, "coffee").await;
  let author_before = table_count(c, "author").await;

  c.migrate_from_toml_path(path).await.unwrap();

  assert_eq!(table_count(c, "coffee").await, coffee_before + 1);
  assert_eq!(table_count(c, "author").await, author_before);

  let more_stuff = UserMigrationGroup::new("more_stuff", 2);
  let mut db_migrations = VectorUsize::new();
  c._executor_mut().migrations(buffer_cmd, &more_stuff, &mut db_migrations).await.unwrap();
  assert_eq!(db_migrations.len(), 3);
}

pub(crate) async fn rollback_works<E>(
  (buffer_cmd, buffer_db_migrations, buffer_idents, _): (
    &mut String,
    &mut VectorUsize<DbMigration>,
    &mut VectorUsize<Identifier>,
    &mut VectorUsize<MigrationStatus>,
  ),
  c: &mut Commands<E>,
  aux: AuxTestParams,
) where
  E: SchemaManagement,
  <E::Database as CodecController>::Error: Debug,
{
  let path = Path::new("../.test-utils/wtx.toml");
  c.migrate_from_toml_path(path).await.unwrap();
  c.rollback_from_toml(path, None).await.unwrap();
  let initial = UserMigrationGroup::new("initial", 1);
  let more_stuff = UserMigrationGroup::new("more_stuff", 2);

  c._executor_mut().migrations(buffer_cmd, &initial, buffer_db_migrations).await.unwrap();
  assert_eq!(buffer_db_migrations.len(), 0);

  c._executor_mut().migrations(buffer_cmd, &more_stuff, buffer_db_migrations).await.unwrap();
  assert_eq!(buffer_db_migrations.len(), 0);

  c._executor_mut().table_names(buffer_cmd, buffer_idents, aux.default_schema).await.unwrap();
  assert_eq!(buffer_idents.len(), aux.schema_regulator);
  buffer_idents.clear();

  c._executor_mut().table_names(buffer_cmd, buffer_idents, aux.wtx_schema).await.unwrap();
  assert_eq!(buffer_idents.len(), 2);
  buffer_idents.clear();
}

async fn table_count<E>(c: &mut Commands<E>, table: &str) -> u64
where
  E: SchemaManagement,
  for<'exec> u64: Decode<'exec, E::Database>,
  <E::Database as CodecController>::Error: Debug,
{
  let cmd = alloc::format!("SELECT COUNT(*) FROM {table}");
  let records = c._executor_mut().execute_stmt_many(cmd.as_str(), (), |_| Ok(())).await.unwrap();
  records.get(0).unwrap().decode::<_, u64>(0).unwrap()
}
