{
  writeShellApplication,
  gitMinimal,
  resvg,
}:

# Renders the web UI's PNG icons from web/public/icon.svg, the one drawing of the
# icon. Run it after changing that file and commit what it writes.
writeShellApplication {
  name = "afterimage-icons";
  runtimeInputs = [
    gitMinimal
    resvg
  ];
  text = ''
    cd "$(git rev-parse --show-toplevel)/web/public"

    # The disc's color, and the comet drawn on it.
    ground=$(sed -n 's/.*<circle cx="48" cy="48" r="48" fill="\([^"]*\)".*/\1/p' icon.svg)
    [ -n "$ground" ] || { echo 'icon.svg has no disc to take the color from' >&2; exit 1; }
    comet=$(sed -e '1d' -e '$d' -e '/<!--/,/-->/d' -e '/<circle cx="48" cy="48" r="48"/d' icon.svg)

    # Platforms that cut their own shape out of a full square (maskable icons,
    # iOS) get the comet on a square of the disc's color. The drawing holds it at
    # 88%; scaling that by 9/11 leaves it at 72%, inside the central 80% circle
    # every launcher's mask keeps.
    square='<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 96 96">'
    square+="<rect width=\"96\" height=\"96\" fill=\"$ground\"/>"
    square+="<g transform=\"translate(8.7273 8.7273) scale(0.81818)\">$comet</g></svg>"

    # Purpose "any": the disc itself, on transparency.
    resvg -w 192 -h 192 icon.svg icon-192.png
    resvg -w 512 -h 512 icon.svg icon-512.png
    # Purpose "maskable", and iOS, which fills transparency with black.
    resvg -w 512 -h 512 - icon-maskable-512.png <<< "$square"
    resvg -w 180 -h 180 - apple-touch-icon.png <<< "$square"
  '';
  meta.description = "Render the PNG icons from web/public/icon.svg";
}
