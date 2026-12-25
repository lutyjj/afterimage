{
  lib,
  writeShellApplication,
  gitMinimal,
  craneLib,
  cargoWorkspace,
  curl,
}:

let
  conformance = craneLib.buildPackage (
    cargoWorkspace.args
    // {
      cargoExtraArgs = "--locked --package afterimage-conformance";
      doCheck = false;
    }
  );
in
# Refreshes model/trmnl/device-api.json from TRMNL's published API document.
# Review the diff: a changed excerpt means TRMNL changed the device contract.
writeShellApplication {
  name = "trmnl-excerpt";
  runtimeInputs = [
    gitMinimal
    curl
  ];
  text = ''
    cd "$(git rev-parse --show-toplevel)/model/trmnl"
    source=https://trmnl.com/api-docs/openapi.json
    # The whole excerpt is read before the file is written, so a failure leaves it
    # as it was.
    excerpt=$(curl -fsS "$source" |
      ${lib.getExe' conformance "trmnl-excerpt"} --source "$source" --retrieved "$(date -u +%F)")
    echo "$excerpt" > device-api.json
  '';
  meta.description = "Refresh the excerpt of TRMNL's device API";
}
