_: {
  flake.nixosModules.syncthing = {
    config,
    lib,
    ...
  }: let
    hostName = config.dotfiles.hostname;
    home = config.dotfiles.homeDirectory;
    devices = {
      steamdeck.id = "WCL7TL2-6ETVCHR-MHANPVG-VIKBAXN-FN77S6C-BHAHUAZ-2DJZW7K-NL3VYQT";
      laptop.id = "4QK6AWN-PDVV3HD-DNJ7OMT-TEK4ACF-K3NYTQV-S4EEIXE-OBBJH4X-CR5LQQ2";
      iphone.id = "3ASOP7Q-XL7QZC3-DA5HBVZ-6H62A3X-QF5OSN4-FSZNW3B-C3CDLPB-XAIZUAU";
    };

    peers = lib.filterAttrs (name: _: name != hostName) devices;
  in {
    services.syncthing = {
      enable = true;

      user = config.dotfiles.username;
      group = "users";
      configDir = "${home}/.config/syncthing";
      databaseDir = "${home}/.local/state/syncthing";

      settings = {
        devices = peers;

        folders = {
          keepass = {
            path = "~/Sync/keepass";
            id = "keepass"; # must be identical on every device
            label = "KeePass";
            devices = lib.attrNames peers;
            type = "sendreceive";
            ignorePerms = true;

            versioning = {
              type = "staggered";
              fsPath = "${home}/.local/state/syncthing-versions/keepass";
              params = {
                cleanInterval = "3600";
                maxAge = "7776000";
              };
            };

            ignorePatterns = [
              "(?d).~lock.*"
              "(?d).stfolder"
              "(?d).stignore"
              "(?d).stversions"
              "(?d)*.tmp"
              "(?d).DS_Store"
            ];
          };

          Notes = {
            path = "~/Sync/Notes";
            id = "Notes";
            label = "Notes";
            devices = lib.attrNames peers;
            type = "sendreceive";
            ignorePerms = true;

            versioning = {
              type = "staggered";
              fsPath = "${home}/.local/state/syncthing-versions/Notes";
              params = {
                cleanInterval = "3600";
                maxAge = "7776000";
              };
            };

            ignorePatterns = [
              "(?d).~lock.*"
              "(?d).stfolder"
              "(?d).stignore"
              "(?d).stversions"
              "(?d)*.tmp"
              "(?d).DS_Store"
            ];
          };

          Music = {
            path = "~/Music";
            id = "Music";
            label = "Music";
            devices = lib.attrNames peers;
            type = "sendreceive";
            ignorePerms = true;

            ignorePatterns = [
              "(?d).stfolder"
              "(?d).stignore"
              "(?d).stversions"
              "(?d).DS_Store"
              "(?d)Thumbs.db"
              "(?d)desktop.ini"
              "(?d)*.tmp"
              "(?d)*.part"
              "(?d)*.crdownload"
            ];
          };
        };

        options = {
          urAccepted = -1;
          localAnnounceEnabled = true;
          relaysEnabled = true;
        };

        gui.theme = "black";
      };
    };

    systemd.services.syncthing.serviceConfig.UMask = "0077";
  };
}
