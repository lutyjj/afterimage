{
  lib,
  craneLib,
  pkg-config,
  aws-lc,
  sqlite,
  contract,
  design,
}:

let
  fs = lib.fileset;
  root = ../.;
  inherit (lib.importTOML ../Cargo.toml) workspace;

  crates = lib.attrNames (builtins.readDir ../crates);
  inCrates = part: map (crate: fs.maybeMissing (../crates + "/${crate}/${part}")) crates;
  # What the crates compile from, so a change to a test leaves the release alone.
  sources = fs.unions (
    [
      ../Cargo.toml
      ../Cargo.lock
    ]
    ++ lib.concatMap inCrates [
      "Cargo.toml"
      "build.rs"
      "catalog"
      "migrations"
      "src"
    ]
  );

  # Building the workspace's own crates, for every derivation that does.
  args = {
    pname = "afterimage";
    inherit (workspace.package) version;
    strictDeps = true;

    src = fs.toSource {
      inherit root;
      fileset = sources;
    };
    # The contract and the design as `nix run .#generate` writes them, with their
    # store timestamps, so cargo finds them unchanged from one derivation to the
    # next.
    postPatch = ''
      cp -r --no-preserve=mode --preserve=timestamps ${contract} gen
      cp -r --no-preserve=mode --preserve=timestamps ${design} gen/design
    '';

    nativeBuildInputs = [ pkg-config ];
    buildInputs = [
      aws-lc
      sqlite
    ];
    # aws-lc-sys finds the system AWS-LC on its own; libsqlite3-sys compiles its
    # bundled SQLite unless told to look for the system's.
    env.LIBSQLITE3_SYS_USE_PKG_CONFIG = "1";
  };
in
{
  inherit args;

  # Checking them: unoptimized as in a checkout, which compiles in a fraction of
  # the release's time, with the tests and the files they read. Nothing builds on
  # a check, so it keeps no cargo artifacts.
  checkArgs = args // {
    CARGO_PROFILE = "dev";
    cargoArtifacts = craneLib.buildDepsOnly (args // { CARGO_PROFILE = "dev"; });
    doInstallCargoArtifacts = false;
    src = fs.toSource {
      inherit root;
      fileset = fs.unions [
        sources
        ../.config
        ../crates
        ../model/trmnl
      ];
    };
  };
}
