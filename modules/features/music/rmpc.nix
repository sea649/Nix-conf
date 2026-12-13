{...}: {
  flake.nixosModules.rmpc = {
    config,
    pkgs,
    ...
  }: let
    mpdConf = pkgs.writeText "mpd.conf" ''
      music_directory "${config.dotfiles.homeDirectory}/Music"
      playlist_directory "${config.dotfiles.homeDirectory}/.local/share/mpd/playlists"
      db_file "${config.dotfiles.homeDirectory}/.local/share/mpd/tag_cache"
      state_file "${config.dotfiles.homeDirectory}/.local/share/mpd/state"
      sticker_file "${config.dotfiles.homeDirectory}/.local/share/mpd/sticker.sql"
      auto_update "yes"
      bind_to_address "127.0.0.1"
      port "6600"

      audio_output {
          type "pipewire"
          name "PipeWire"
      }
    '';
  in {
    environment.systemPackages = [pkgs.rmpc pkgs.mpc];

    systemd.user.services.mpd = {
      description = "Music Player Daemon";
      wantedBy = ["default.target"];
      wants = ["pipewire.service" "wireplumber.service"];
      after = ["pipewire.service" "wireplumber.service"];

      serviceConfig = {
        Type = "notify";
        ExecStart = "${pkgs.mpd}/bin/mpd --systemd ${mpdConf}";
        Restart = "on-failure";
        RestartSec = 5;
      };
    };

    systemd.tmpfiles.rules = [
      "d ${config.dotfiles.homeDirectory}/.local/share/mpd/playlists 0700 ${config.dotfiles.username} users -"
    ];

    hjem.users.${config.dotfiles.username}.files = {
      ".config/rmpc/config.ron".text = ''
        (
            address: "127.0.0.1:6600",
            lyrics_dir: Some("/home/sea/Music"),
        )
      '';
    };
  };
}
