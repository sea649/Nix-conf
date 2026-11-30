{...}: {
  languages.rust = {
    enable = true;
    channel = "stable";
    components = ["rustc" "cargo" "clippy" "rustfmt" "rust-analyzer"];
  };

  env.DEVSHELL_NAME = "  devenv/#cba6f7|󰧨  Amane/#89dceb";
}
