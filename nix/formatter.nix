{
  treefmt,
  toolchain,
  nixfmt,
  prettier,
  ruff,
}:

# `nix fmt`: one command for every language here, and the check that it ran.
treefmt.withConfig {
  runtimeInputs = [
    toolchain
    nixfmt
    prettier
    ruff
  ];
  settings = {
    on-unmatched = "info";
    formatter = {
      nixfmt = {
        command = "nixfmt";
        includes = [ "*.nix" ];
      };
      rustfmt = {
        command = "rustfmt";
        options = [
          "--edition"
          "2024"
        ];
        includes = [ "*.rs" ];
      };
      prettier = {
        command = "prettier";
        options = [ "--write" ];
        includes = [
          "web/**/*.css"
          "web/**/*.html"
          "web/**/*.json"
          "web/**/*.ts"
          "web/**/*.tsx"
          "web/**/*.webmanifest"
        ];
      };
      ruff = {
        command = "ruff";
        options = [ "format" ];
        includes = [ "*.py" ];
      };
    };
  };
}
