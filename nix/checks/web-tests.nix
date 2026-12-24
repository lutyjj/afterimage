{ pnpmWorkspace }:

# The web UI's unit tests.
pnpmWorkspace {
  pname = "afterimage-web-tests";
  files = [
    ../../web/index.html
    ../../web/src
    ../../web/tsconfig.json
    ../../web/vite.config.ts
  ];
  pnpmBuildScript = "test";
  installPhase = "touch $out";
}
