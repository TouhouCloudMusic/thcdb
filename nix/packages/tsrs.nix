{
  stdenvNoCC,
  fetchurl,
  version,
}:
let
  inherit (stdenvNoCC.hostPlatform) node system;
in
stdenvNoCC.mkDerivation {
  pname = "tsrs";
  inherit version;
  src = fetchurl {
    url = "https://registry.npmjs.org/@tsrs/linux-${node.arch}-musl/-/linux-${node.arch}-musl-${version}.tgz";
    hash =
      {
        x86_64-linux = "sha512-dWMDccdQ+/IRiwZ11dveCcTPSxAD+p97y8cYwa8gzolhITRUonSZeiHSZV5mTaCZ80yimL3BWWPjnAyMctFTrA==";
        aarch64-linux = "sha512-ZK48+7ARSUJUQyEXZIPZb0lEYJa8sBkKOMzQybIxZg64yjFTvGomKb66n8dOJ+lywCm74J7SpJ3YxeZ5JTdqxA==";
      }
      .${system};
  };
  installPhase = ''
    runHook preInstall
    mkdir -p "$out/libexec/tsrs"
    install -m755 tsrs "$out/libexec/tsrs"
    install -m644 lib*.d.ts "$out/libexec/tsrs"
    runHook postInstall
  '';
}
