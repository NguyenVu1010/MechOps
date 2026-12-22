#!/usr/bin/env bash
# explore-e2e, một lần mỗi lượt (image dev của platform): CA instance, migration, admin, token enroll,
# cert MQTT cho robotics-backend (service-cert thật, có ACL). Cert server của platform có thêm tên
# `x-rbe`: robotics-backend dùng chung cert server đó làm cert Coord API (chỉ trong E2E, clarify 2).
set -euo pipefail
B=/cache/target/debug/mechops-server
mkdir -p /x/ca /x/assets /x/coord /x/shared
"$B" init-ca --broker-names x-emqx,localhost --server-names x-platform,x-rbe,localhost
"$B" migrate
"$B" user create --email admin@e2e.local --role admin --if-missing
"$B" token create --created-by e2e > /x/shared/token
openssl req -new -newkey ec -pkeyopt ec_paramgen_curve:P-256 -nodes -subj "/CN=svc-coord-a" \
  -keyout /x/coord/coord.key -out /x/coord/coord.csr 2>/dev/null
"$B" service-cert --service coord --instance a --csr /x/coord/coord.csr > /x/coord/chain.pem
# stdout: cert rồi CA. Giữ cert đầu.
awk '/BEGIN CERTIFICATE/{n++} n==1' /x/coord/chain.pem > /x/coord/coord.pem
chmod -R a+rX /x
echo "x-init ok"
