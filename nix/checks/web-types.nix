{ pnpmWorkspace }:

# The type checker, over the web UI and the generated client it compiles.
pnpmWorkspace {
  pname = "afterimage-web-types";
  files = [
    ../../web/src
    ../../web/tsconfig.json
    ../../web/vite.config.ts
  ];
  pnpmBuildScript = "typecheck";
  installPhase = "touch $out";
}
