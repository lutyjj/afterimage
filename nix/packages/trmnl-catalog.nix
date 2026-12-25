{
  writeShellApplication,
  gitMinimal,
  curl,
  jq,
}:

# Refreshes crates/trmnl/catalog/ from TRMNL's public catalogue: the display models
# (`GET /api/models`) and palettes (`GET /api/palettes`) the server renders for.
writeShellApplication {
  name = "trmnl-catalog";
  runtimeInputs = [
    gitMinimal
    curl
    jq
  ];
  text = ''
    cd "$(git rev-parse --show-toplevel)/crates/trmnl/catalog"
    for list in models palettes; do
      # The whole answer is read before the file is written, so a failed request
      # leaves the list as it was.
      answer=$(curl -fsS -A afterimage "https://trmnl.com/api/$list" | jq -e --sort-keys --indent 1 .)
      echo "$answer" > "$list.json"
    done
  '';
  meta.description = "Refresh TRMNL's display models and palettes";
}
