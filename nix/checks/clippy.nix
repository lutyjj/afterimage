{ craneLib, cargoWorkspace }:

craneLib.cargoClippy (
  cargoWorkspace.checkArgs
  // {
    cargoClippyExtraArgs = "--all-targets -- --deny warnings";
  }
)
