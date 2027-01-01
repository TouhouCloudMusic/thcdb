{ pkgs }:
let
  inherit (pkgs) lib;
  webPackage = lib.importJSON ../web/package.json;
  webPlaywrightVersion = webPackage.devDependencies.playwright;

  pnpm = pkgs.callPackage ./packages/pnpm.nix {
    version = lib.removePrefix "pnpm@" webPackage.packageManager;
  };
  tsrs = pkgs.callPackage ./packages/tsrs.nix {
    version = webPackage.devDependencies.tsrs;
  };
  playwrightBrowsers = pkgs.playwright-driver.browsers.override {
    withFirefox = false;
    withWebkit = false;
  };
  packages = [
    pkgs.just
    pkgs.nodejs_24
    pnpm
  ];
  browserEnv = ''
    export PLAYWRIGHT_SKIP_BROWSER_DOWNLOAD=1
    export PLAYWRIGHT_BROWSERS_PATH=${playwrightBrowsers}
    export PLAYWRIGHT_SKIP_VALIDATE_HOST_REQUIREMENTS=true
  '';

  pnpmDeps = pkgs.fetchPnpmDeps {
    pname = "thcdb-web";
    pnpm = pnpm // {
      nodejs-slim = pkgs.nodejs-slim_24;
    };
    src = lib.fileset.toSource {
      root = ../web;
      fileset = lib.fileset.unions [
        ../web/.npmrc
        ../web/.pnpmfile.mjs
        ../web/package.json
        ../web/pnpm-lock.yaml
        ../web/pnpm-workspace.yaml
        ../web/patches
        (lib.fileset.fileFilter (file: file.name == "package.json") ../web/packages)
      ];
    };
    fetcherVersion = 5;
    hash = "sha256-RWnwAKD14ZSeKpSwbDDXvmP5m8OcYyewPz8ENKuFnHc=";
  };

  runWeb =
    name: command:
    pkgs.stdenvNoCC.mkDerivation {
      inherit name pnpmDeps;
      src = ../web;
      nativeBuildInputs = packages ++ [ pkgs.pnpmConfigHook ];
      CI = "true";
      TSRS_BINARY = "${tsrs}/libexec/tsrs/tsrs";
      pnpmInstallFlags = [ "--ignore-scripts=false" ];
      buildPhase = command;
      installPhase = "touch $out";
    };

  package = (runWeb "thcdb-web" "pnpm run build").overrideAttrs {
    installPhase = "mv dist $out";
  };
in
assert
  pkgs.playwright-driver.version == webPlaywrightVersion
  || throw ''
    Playwright version mismatch:
    nix: ${pkgs.playwright-driver.version}
    node: ${webPlaywrightVersion}
  '';
{
  inherit package;
  devShell = pkgs.mkShellNoCC {
    inherit packages;
    shellHook = ''
      export TSRS_BINARY=${tsrs}/libexec/tsrs/tsrs
      ${browserEnv}
    '';
  };
  checks = {
    web-fmt = runWeb "web-fmt" "just fmt-check";
    web-check = runWeb "web-check" "just check";
    web-test = runWeb "web-test" ''
      ${browserEnv}
      export FONTCONFIG_FILE=${pkgs.makeFontsConf { fontDirectories = [ pkgs.liberation_ttf ]; }}
      just test
    '';
    web-build = package;
  };
}
