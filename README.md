# Context Speak

A Chromium extension for sending selected text to a local command from the
context menu.

# Native programs : 
## piperplay (Script sh, must be installed to ~/.local/bin/.  )
     cp piperplay ~/.local/bin/piperplay -v

### Export variables for piperplay in ~/.zshrc or ~/.bashrc
export PATH="$PATH:$HOME/.local/bin:/usr/local/bin:/usr/bin:/bin"
export PIPER_VOICES_PATH="$HOME/piper/voices"

### Test piperplay
     echo hello | piperplay en
     echo bonsoir | piperplay fr
### Set your voices in  `~/.local/bin/piperplay`
export PIPER_VOICE_FR="$HOME/.local/share/piper/voices/fr_FR-upmc-medium.onnx"
export PIPER_VOICE_EN="$HOME/.local/share/piper/voices/en_US-lessac-medium.onnx"

## native-host (Rust program), 
    cargo build --release
    ./install.sh
    ./create_manifest_native_messaging.sh   EXTENSION_ID      ##__You will found extension under detail when the extension is load in your browser__


## Current status

The extension adds a “Speak selection” item when text is selected. The local
command integration is not implemented yet.

## Important : 

This was created for org.ecosia.Browser installed with flatpak.
But should work within other chromium based browser with adjustments in scripts files.

### Create config file for native-host (rust): 
```
    mkdir -p ~/.config/context-speak

    cat > ~/.config/context-speak/config.json <<'EOF'
    {
    "piper_voices_path": "/chemin/vers/ton/dossier/voices"
    }
    EOF
```
### You might have to set some permissions
flatpak override --user --talk-name=org.freedesktop.Flatpak org.ecosia.Browser


## Load the extension

1. Open the browser's extensions page.
2. Enable Developer mode.
3. Choose “Load unpacked” and select this directory.
4. Select text on a webpage and open the context menu.
