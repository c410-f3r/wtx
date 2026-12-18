# Encrypted Connections

It usually isn't straightforward to stablish encrypted connections with PostgreSQL, worse yet, `wtx` has a set of limited SSL policies that doesn't allow the by-passing of invalid certificates.

The following sections will briefly demonstrate how to configure both servers and clients to establish encrypted connections using self-signed certificates with Podman or Docker. Most of the procedures can be adapted for non-containerized environments and also for certificates issued by trusted actors.

In case of doubt, always remember that a server needs a key and a certificate while both parties need a root authority certificate. Sometimes even a CA certificate isn't necessary.

## Generate certificates

Just an example, you can use other tools like `cert-manager` or other algorithms like `ed25519`.

```bash
CERTS_DIR="SOME_DIRECTORY"
openssl req -newkey rsa:2048 -nodes -subj "/C=FI/CN=Vahid" -keyout $CERTS_DIR/ee-secret.pem -out $CERTS_DIR/ee-csr.pem
openssl x509 -signkey $CERTS_DIR/ee-secret.pem -in $CERTS_DIR/ee-csr.pem -req -days 1825 -out $CERTS_DIR/ee-cert.pem
openssl req -x509 -sha256 -nodes -subj "/C=FI/CN=Vahid" -days 1825 -newkey rsa:2048 -keyout $CERTS_DIR/root-ca-secret.pem -out $CERTS_DIR/root-ca-cert.pem
cat <<'EOF' >> $CERTS_DIR/localhost.ext
authorityKeyIdentifier=keyid,issuer
basicConstraints=CA:FALSE
subjectAltName = @alt_names
[alt_names]
DNS.1 = localhost
IP.1 = 127.0.0.1
EOF
openssl x509 -req -CA $CERTS_DIR/root-ca-cert.pem -CAkey $CERTS_DIR/root-ca-secret.pem -in $CERTS_DIR/ee-csr.pem -out $CERTS_DIR/ee-cert.pem -days 1825 -CAcreateserial -extfile $CERTS_DIR/localhost.ext
rm $CERTS_DIR/ee-csr.pem
rm $CERTS_DIR/localhost.ext
rm $CERTS_DIR/root-ca-cert.srl
```

## PostgreSQL

You need to place these certificates in the container at the specified location ***AND*** set the same files as read-only for the current user. As far as I can tell, there are three possible ways.

1. Create a custom Docker image.
2. List a set of volume mappings alongside some initial script.
3. Inline certificates in `docker-entrypoint-initdb.d`

Let's use option 3 for the sake of simplicity with a script named `setup.sh`.


```bash
#!/usr/bin/env bash

echo "Contents of the generated root CA certificate file" > $PGDATA/root-ca-cert.pem
echo "Contents of the generated certificate file" > $PGDATA/ee-cert.pem
echo "Contents of the generated key file" > $PGDATA/ee-secret.pem

chmod 0600 $PGDATA/ee-secret.pem

cat >> "$PGDATA/postgresql.conf" <<-EOF
ssl = on
ssl_ca_file = 'root-ca-cert.pem'
ssl_cert_file = 'ee-cert.pem'
ssl_key_file = 'ee-secret.pem'
EOF
```

Everything should be ready on the server side.

```bash
podman run \
  --name SOME_CONTAINER_NAME \
  -d \
  -e POSTGRES_DB=SOME_DB \
  -e POSTGRES_PASSWORD=SOME_PASSWORD \
  -p 5432:5432 \
  -v SOME_DIRECTORY/setup.sh:/docker-entrypoint-initdb.d/setup.sh \
  docker.io/library/postgres:18
```

Now it is just a matter of including the root CA certificate in the `wtx` client. With everything properly configured, a successful encrypted connection should be expected.

```rust,edition2024,no_run
extern crate wtx;

pub async fn postgres_client(
  root_ca: &[u8],
  uri_str: &str,
) -> wtx::Result<wtx::database::client::postgres::PostgresClient<
  wtx::Error,
  std::net::TcpStream,
  wtx::tls::TrustedCtx
>> {
  use std::net::TcpStream;
  use wtx::{
    database::client::postgres::{ClientBuffer, Config, PostgresClient},
    tls::{TlsConfig, TlsConnectorBuilder},
  };
  let uri = wtx::net::Uri::new(uri_str);
  let mut tls_connector = TlsConnectorBuilder::std(uri)
    .build(TlsConfig::from_trust_anchors_pem([root_ca])?)
    .await?;
  PostgresClient::connect(
    ClientBuffer::new(usize::MAX, tls_connector.rng_mut()),
    &Config::from_uri(&uri)?,
    tls_connector,
  )
  .await
}
```