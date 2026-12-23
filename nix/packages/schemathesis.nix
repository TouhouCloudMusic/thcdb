{
  buildFHSEnv,
  writeShellScript,
}:
buildFHSEnv {
  name = "schemathesis";
  targetPkgs =
    pkgs': with pkgs'; [
      python3
      uv
    ];
  runScript = writeShellScript "schemathesis-fhs" ''
    export UV_NO_MANAGED_PYTHON=1
    exec uvx schemathesis "$@"
  '';
}
