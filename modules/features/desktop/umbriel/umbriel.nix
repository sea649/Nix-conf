{inputs, ...}: {
  flake.nixosModules.umbriel = {
    pkgs,
    lib,
    config,
    ...
  }: let
    hostConfig = config.dotfiles.umbrielConfig;

    hostInclude =
      if hostConfig == null
      then
        lib.warn "umbriel: dotfiles.umbrielConfig is null for ${config.dotfiles.hostname}; only the shared default.conf will be loaded"
        ""
      else ''
        [include.optional]
        files = ["${hostConfig}"]
      '';

    umbrielConfig = pkgs.writeText "umbriel.conf" ''
      [include]
      files = ["${./default.conf}"]

      ${hostInclude}
    '';
  in {
    imports = [inputs.umbriel.nixosModules.default];

    programs.umbriel = {
      enable = true;
    };

    environment.systemPackages = with pkgs; [wlr-randr wlrctl];

    systemd.user.services.umbriel.serviceConfig.ExecStart = lib.mkForce [
      ""
      "${lib.getExe config.programs.umbriel.package} -c ${umbrielConfig}"
    ];
  };
}
