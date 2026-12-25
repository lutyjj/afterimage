{
  lib,
  stdenvNoCC,
  fetchPnpmDeps,
  pnpmBuildHook,
  pnpmConfigHook,
  pnpm,
  nodejs,
  contract,
}:

# A derivation that runs one of the web UI's scripts, `pnpmBuildScript`, with the
# workspace's packages installed: `files` are the sources it reads besides the
# manifests, and the rest goes to mkDerivation.
let
  fs = lib.fileset;
  root = ../.;
  inherit ((lib.importTOML ../Cargo.toml).workspace.package) version;
  manifests = [
    ../package.json
    ../pnpm-lock.yaml
    ../pnpm-workspace.yaml
    ../web/package.json
  ];
  source =
    files:
    fs.toSource {
      inherit root;
      fileset = fs.unions (manifests ++ files);
    };
  # The workspace includes the generated client, laid out as a checkout has it.
  postPatch = "cp -r --no-preserve=mode ${contract} gen";

  # Fetched once into a fixed output. After changing pnpm-lock.yaml, set
  # `hash = lib.fakeHash;`, run `nix build .#web`, and copy the hash Nix reports.
  pnpmDeps = fetchPnpmDeps {
    pname = "afterimage-web";
    inherit version postPatch pnpm;
    src = source [ ];
    fetcherVersion = 5;
    hash = "sha256-oaeMAdo+3WwKCVOopnUQAe+0btRktyUg6vm/7tjz4Zg=";
  };
in
{ files, ... }@args:
stdenvNoCC.mkDerivation (
  removeAttrs args [ "files" ]
  // {
    inherit version postPatch pnpmDeps;
    src = source files;
    nativeBuildInputs = [
      nodejs
      pnpm
      pnpmConfigHook
      pnpmBuildHook
    ];
    pnpmFlags = [ "--filter=afterimage-web" ];
  }
)
