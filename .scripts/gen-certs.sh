#!/usr/bin/env bash

set -euxo pipefail

CERTS_DIR="$(dirname $0)/../.certs"
TEST_UTILS_DIR="$(dirname $0)/../.test-utils"

db_file_init() {
    local local_file=$1;
    local remote_data_dir=$2

    echo "#!/usr/bin/env bash" > $local_file
    echo "echo \"$(cat $CERTS_DIR/root-ca-cert.pem)\" > $remote_data_dir/root-ca-cert.pem" >> $local_file
    echo "echo \"$(cat $CERTS_DIR/ee-cert.pem)\" > $remote_data_dir/ee-cert.pem" >> $local_file
    echo "echo \"$(cat $CERTS_DIR/ee-secret.pem)\" > $remote_data_dir/ee-secret.pem" >> $local_file
}

openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:secp384r1 -out "$CERTS_DIR/ee-secret.pem"
openssl req -new -key "$CERTS_DIR/ee-secret.pem" -subj "/C=FI/CN=Vahid" -out "$CERTS_DIR/ee-csr.pem"

openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:secp384r1 -out "$CERTS_DIR/root-ca-secret.pem"
openssl req -x509 -sha384 -days 3650 -subj "/C=FI/CN=Vahid Root CA" \
    -key "$CERTS_DIR/root-ca-secret.pem" \
    -out "$CERTS_DIR/root-ca-cert.pem" \
    -addext "authorityKeyIdentifier=keyid:always,issuer" \
    -addext "basicConstraints=critical,CA:TRUE" \
    -addext "subjectKeyIdentifier=hash"

cat <<'EOF' > "$CERTS_DIR/localhost.ext"
authorityKeyIdentifier=keyid,issuer
basicConstraints=CA:FALSE
subjectAltName = @alt_names
subjectKeyIdentifier=hash
[alt_names]
DNS.1 = localhost
IP.1 = 127.0.0.1
EOF

openssl x509 -req -sha384 -CA "$CERTS_DIR/root-ca-cert.pem" -CAkey "$CERTS_DIR/root-ca-secret.pem" \
    -in "$CERTS_DIR/ee-csr.pem" -out "$CERTS_DIR/ee-cert.pem" \
    -days 398 -CAcreateserial -extfile "$CERTS_DIR/localhost.ext"

cat "$CERTS_DIR/ee-cert.pem" "$CERTS_DIR/root-ca-cert.pem" > "$CERTS_DIR/ee-chain.pem"
rm "$CERTS_DIR/ee-csr.pem" "$CERTS_DIR/localhost.ext" "$CERTS_DIR/root-ca-cert.srl"

# PostgreSQL

POSTGRES_LOCAL_FILE="$TEST_UTILS_DIR/postgres.sh"
POSTGRES_REMOTE_DATA_DIR="\$PGDATA"

db_file_init $POSTGRES_LOCAL_FILE $POSTGRES_REMOTE_DATA_DIR

echo "chmod 0600 \$PGDATA/ee-secret.pem" >> $POSTGRES_LOCAL_FILE

echo "cat >> \"$POSTGRES_REMOTE_DATA_DIR/postgresql.conf\" <<-EOF
ssl = on
ssl_ca_file = 'root-ca-cert.pem'
ssl_cert_file = 'ee-cert.pem'
ssl_key_file = 'ee-secret.pem'
EOF" >> $POSTGRES_LOCAL_FILE

echo "cat > \"$POSTGRES_REMOTE_DATA_DIR/pg_hba.conf\" <<-EOF
host    all wtx_scram   0.0.0.0/0   scram-sha-256
host    all wtx_scram       ::0/0   scram-sha-256
EOF

psql -v ON_ERROR_STOP=1 --username "\$POSTGRES_USER" <<-EOF
    SET password_encryption TO 'scram-sha-256';
    CREATE ROLE wtx_scram PASSWORD 'wtx' CREATEDB LOGIN;
    GRANT ALL ON DATABASE wtx TO wtx_scram;
    ALTER DATABASE wtx OWNER TO wtx_scram;
EOF" >> $POSTGRES_LOCAL_FILE
