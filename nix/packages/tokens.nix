{
  lib,
  writeShellApplication,
  python3,
  playwright-driver,
}:

let
  # The generator with the release pins it reads, laid out as in tools/.
  source = lib.fileset.toSource {
    root = ../../tools;
    fileset = lib.fileset.unions [
      ../../tools/tokens
      ../../tools/trmnl-release.json
    ];
  };
in
# tools/tokens/generate.py with the Python, Playwright and headless Chromium it
# needs. Chromium runs here only, never in the server.
writeShellApplication {
  name = "afterimage-tokens";
  runtimeInputs = [ (python3.withPackages (packages: [ packages.playwright ])) ];
  runtimeEnv = {
    PLAYWRIGHT_BROWSERS_PATH = playwright-driver.browsers.override {
      withChromium = false;
      withFirefox = false;
      withWebkit = false;
      withFfmpeg = false;
    };
    PLAYWRIGHT_SKIP_VALIDATE_HOST_REQUIREMENTS = "true";
  };
  text = ''
    exec python3 -I ${source}/tokens/generate.py "$@"
  '';
  passthru = { inherit source; };
  meta.description = "Resolve the design tokens of TRMNL's design system";
}
