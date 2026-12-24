{
  lib,
  craneLib,
  cargoWorkspace,
}:

let
  inherit (lib.importTOML ../../crates/server/Cargo.toml) package;
  # The dependencies build with the server's own flags: another selection of
  # packages could select other features and build them again.
  args = cargoWorkspace.args // {
    cargoExtraArgs = "--locked --package ${package.name}";
    doCheck = false;
  };
in
craneLib.buildPackage (
  args
  // {
    cargoArtifacts = craneLib.buildDepsOnly (args // { cargoCheckCommand = "true"; });
    meta = {
      inherit (package) description;
      license = lib.licenses.mit;
      mainProgram = "afterimage";
      platforms = lib.platforms.linux;
    };
  }
)
