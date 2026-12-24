{
  runCommand,
  python3,
  tokens,
}:

# The token generator's reading of the stylesheet, tested without a browser.
runCommand "afterimage-tokens-test" { nativeBuildInputs = [ python3 ]; } ''
  cd ${tokens.source}/tokens
  PYTHONDONTWRITEBYTECODE=1 python3 -m unittest -v test_generate
  touch $out
''
