# feather-player-bin

Installs the release's Linux build to `/usr/bin`. The release workflow fills in the version and checksum,
builds and signs the package (`ARCH_SIGNING_KEY`, public key in `packaging/arch/feather.asc`) and uploads
it with a signed index to the `arch` release, which is the pacman repository. Then it installs it from
there as a test.

It would also push to the AUR if `AUR_SSH_KEY` was set. That needs an AUR account and hasn't been done, so
it's not on the AUR.

`feather` is taken: Feather Wallet installs `/usr/bin/feather`.
