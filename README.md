# glizzy-g/music-player
Backend for a music player.

## Design
Use the library to manage tracks, and get a track's path from the library to pass into the player. Generally, the library and the player are fully decoupled (and could be moved to independent crates if I ever saw the need).
### Library
Generally, most frontends should hold one library. Multiple libraries functions fine (i.e. multiple users etc), but a single library is the common use case.

Calling Library::scan(path) adds the given path to the library and scans it recursively for tracks.

### Player
Usually only one player is necessary. The case for multiple players would usually be outputting different audio to multiple devices simultaneously (or, depending on the system's capabilities, the same audio, i.e. on systems with poor output stream merging capabilities).