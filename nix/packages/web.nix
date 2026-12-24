{ pnpmWorkspace }:

# The web UI's static files.
pnpmWorkspace {
  pname = "afterimage-web";
  files = [
    ../../web/index.html
    ../../web/public
    ../../web/src
    ../../web/tsconfig.json
    ../../web/vite.config.ts
  ];
  pnpmBuildScript = "build";
  installPhase = "cp -r web/dist $out";
}
