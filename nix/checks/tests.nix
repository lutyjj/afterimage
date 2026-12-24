{
  craneLib,
  cargoWorkspace,
  mosquitto,
}:

# Every Rust test, the conformance test against TRMNL's document included, with
# the broker the MQTT tests publish to.
craneLib.cargoNextest (
  cargoWorkspace.checkArgs
  // {
    nativeCheckInputs = [ mosquitto ];
    # Every test server keeps its database in memory instead of on the build disk.
    preCheck = "export TMPDIR=/dev/shm";
  }
)
