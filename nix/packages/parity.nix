{
  lib,
  writeShellApplication,
  python3,
  playwright-driver,
  imagemagick,
  server,
  trmnl-release,
}:

# tools/parity/parity.py with what it needs: the server it draws with, Firefox
# for TRMNL's side, ImageMagick for TRMNL's reduction, and the pinned release.
# Pictures go to build/parity in the checkout it runs in, or to $PARITY_OUT.
writeShellApplication {
  name = "afterimage-parity";
  runtimeInputs = [
    (python3.withPackages (packages: [
      packages.numpy
      packages.pillow
      packages.playwright
      packages.pyyaml
    ]))
    imagemagick
  ];
  runtimeEnv = {
    PLAYWRIGHT_BROWSERS_PATH = playwright-driver.browsers.override {
      withChromium = false;
      withChromiumHeadlessShell = false;
      withWebkit = false;
      withFfmpeg = false;
    };
    PLAYWRIGHT_SKIP_VALIDATE_HOST_REQUIREMENTS = "true";
  };
  text = ''
    exec python3 -I ${../../tools/parity}/parity.py ${lib.getExe server} \
      ${trmnl-release} ${../../tools/trmnl-release.json} ${../../crates/trmnl/catalog} \
      "''${PARITY_OUT:-$(git rev-parse --show-toplevel)/build/parity}" "$@"
  '';
  meta.description = "Compare Afterimage's renders with TRMNL's";
}
