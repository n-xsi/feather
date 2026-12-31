"""How the disk image looks when it's opened: the app, and the folder to drag it to. For dmgbuild,
which dmg.sh runs."""

app = defines["app"]

format = "ULFO"
files = [app]
symlinks = {"Applications": "/Applications"}
icon = "assets/macos/icon.icns"
# (With its sharper twin, dmg@2x.png. See mkbackground.py.)
background = "assets/macos/dmg.png"

window_rect = ((240, 200), (560, 360))
default_view = "icon-view"
show_toolbar = show_status_bar = show_sidebar = show_pathbar = show_tab_view = False
icon_size = 128
text_size = 13
icon_locations = {"Feather.app": (150, 160), "Applications": (410, 160)}
