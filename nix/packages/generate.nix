{
  writeShellApplication,
  gitMinimal,
  rsync,
  contract,
  design,
}:

# Writes gen/, which every build in a checkout reads and nobody edits: the
# contract from model/smithy/, and the renderer's design from TRMNL's design
# system. Files that did not change keep their timestamps, so cargo rebuilds only
# what did, and the client keeps its installed packages.
writeShellApplication {
  name = "generate";
  runtimeInputs = [
    gitMinimal
    rsync
  ];
  text = ''
    cd "$(git rev-parse --show-toplevel)"
    write() { rsync --recursive --checksum --delete --chmod=u+w "$@"; }
    write --exclude=node_modules --exclude=/design ${contract}/ gen/
    write ${design}/ gen/design/
  '';
  meta.description = "Generate gen/ from the API model and TRMNL's design system";
}
