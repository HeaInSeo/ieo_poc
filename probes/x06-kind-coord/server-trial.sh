#!/usr/bin/env bash
# Run from the root of a verified X-06 bundle, without changing the user's kubeconfig.
set -euo pipefail
umask 077
cd "$(dirname "$0")"
[[ $EUID -ne 0 && $(uname -sm) == "Linux x86_64" ]] || { echo 'STOP=PLATFORM'; exit 1; }
[[ -z ${CONTAINER_HOST:-}${CONTAINER_CONNECTION:-}${DOCKER_HOST:-} ]] || { echo 'STOP=REMOTE'; exit 1; }
for tool in podman systemd-run jq python3 flock; do
  command -v "$tool" >/dev/null || { echo "STOP=MISSING_$tool"; exit 1; }
done
sha256sum -c --quiet SHA256SUMS || { echo 'STOP=HASH'; exit 1; }
export PATH="$PWD/bin:$PATH" KIND_EXPERIMENTAL_PROVIDER=podman
mkdir trial
export KUBECONFIG="$PWD/trial/kubeconfig"
ev="$PWD/trial/evidence"
mkdir "$ev"
echo "SOURCE=$(cat SOURCE) BUNDLE_FILES=OK"
exec 3>&1 >trial/private.log 2>&1
scope=(systemd-run --user --scope --quiet -p 'Delegate=yes')
stage=DELEGATE
owned=no
verdict=INCONCLUSIVE
finish() {
  local code=$? cleanup=NOT_CREATED
  trap - EXIT
  set +e
  if [[ $stage == CREATE && $owned == no ]]; then cleanup=UNVERIFIED; fi
  if [[ $owned == yes ]]; then
    cleanup=CHECK
    if "${scope[@]}" kind delete cluster --name ieo-x06 --kubeconfig "$KUBECONFIG" &&
       podman ps -a --filter label=io.x-k8s.kind.cluster=ieo-x06 --format '{{.ID}}' > trial/remaining &&
       [[ ! -s trial/remaining ]]; then
      cleanup=OK
    else
      code=1
    fi
  fi
  if [[ $verdict == PASS ]]; then cat trial/metrics.json >&3; fi
  if tar -czf trial/evidence.tar.gz -C trial evidence; then
    echo "EVIDENCE_SHA256=$(sha256sum trial/evidence.tar.gz | cut -d' ' -f1)" >&3
  else
    echo 'ARCHIVE=FAILED' >&3
    code=1
  fi
  echo "X06=$verdict STAGE=$stage CLEANUP=$cleanup RC=$code" >&3
  exit "$code"
}
trap finish EXIT
trap 'exit 130' INT
trap 'exit 143' TERM HUP
"${scope[@]}" podman info --format json >trial/podman.json
stage=ROOTLESS_CGROUPS
jq -e '.host | .security.rootless == true and .cgroupVersion == "v2"
  and (.cgroupControllers | contains(["cpu","memory","pids"]))' trial/podman.json
stage=DISK
graph=$(jq -er '.store.graphRoot' trial/podman.json)
df -h "$graph" "$PWD"
# Decline to fill a shared graph store or leave no room for private evidence.
[[ $(df -Pk "$graph" | awk 'END {print $4}') -ge 8388608 ]]
[[ $(df -Pk "$PWD" | awk 'END {print $4}') -ge 1048576 ]]
stage=CLUSTER_NAME
exec 9>"${XDG_RUNTIME_DIR:?}/ieo-x06.lock"
flock -n 9
"${scope[@]}" kind get clusters >trial/clusters
if grep -Fxq ieo-x06 trial/clusters; then exit 1; fi
podman ps -a --format '{{.Names}}' >trial/containers
if grep -Eq '^ieo-x06-' trial/containers; then exit 1; fi
node=docker.io/kindest/node:v1.35.0@sha256:452d707d4862f52530247495d180205e029056831160e22870e37e3f6c1ac31f
stage=CREATE
echo 'ROOTLESS=OK CGROUPS=OK STAGE=CREATE' >&3
"${scope[@]}" kind create cluster --name ieo-x06 --config probe/kind.yaml \
  --image "$node" --kubeconfig "$KUBECONFIG" --wait 120s
owned=yes
stage=LOAD
"${scope[@]}" kind load image-archive --name ieo-x06 "$PWD/fixture.tar"
stage=KINDNET
k=(kubectl --kubeconfig "$KUBECONFIG" --context kind-ieo-x06 '--request-timeout=180s')
"${k[@]}" wait --for=condition=Ready node --all --timeout=120s
"${k[@]}" -n kube-system rollout status daemonset/kindnet --timeout=120s
stage=PRODUCT_PATHS
echo 'STAGE=PRODUCT_PATHS' >&3
verdict=FAIL
bash probe/run.sh "$KUBECONFIG" "$PWD/config" "$ev"
stage=EVIDENCE
python3 -IB probe/check_evidence.py "$ev" >trial/metrics.json
stage=COMPLETE
verdict=PASS
