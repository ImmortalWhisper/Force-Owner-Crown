# Force Owner Crown

Shows a gold crown beside the actual server owner in Sunbird’s desktop member list, even when Discord hides the usual crown. Only you see it. Server ownership, permissions, roles and messages stay unchanged.

**[Download force-owner-crown.wasm](https://github.com/ImmortalWhisper/Force-Owner-Crown/releases/latest/download/force-owner-crown.wasm)**

## Install

1. Download the `.wasm` file above and keep the filename unchanged.
2. In Sunbird, open **User Settings → Sunbird Settings → Plugins → Install from File**.
3. Select `force-owner-crown.wasm`, review the Gateway permission and enable **Force Owner Crown**.
4. Open a server channel and show the member list. The crown appears beside the owner when their row is visible.

For updates, install the newer file under the same name. To remove the crown, disable the plugin.

## How it works

Sunbird’s **Gateway** permission provides read-only access to the local cache. The plugin looks up the active channel’s server and owner there. It makes no network requests and stores no personal data. It checks for channel changes every half second and refreshes known ownership every 15 seconds. An account switch clears the previous owner.

The plugin uses Sunbird’s member-name decoration. It skips DMs and leaves message headers alone. A missing or outdated cache entry can delay the crown. Sunbird does not report whether Discord already drew its native crown, so both icons can appear.

## Build and test

Built against [Sunbird 0.8.7 at 3b302f74](https://github.com/sunbird-tools/sunbird/tree/3b302f7453b153f6c09f8a2223ecf631cc49bb5b). Use PowerShell 7, Git, Rustup with stable Rust, a native linker, and Binaryen 134.a with `wasm-opt` on PATH or `WASM_OPT` set to its path. Rustup installs the pinned nightly toolchain for the plugin.

```powershell
./build.ps1
python tests/test_owner.py -v
```

The script checks out the pinned SDK in `.sunbird`, runs Sunbird’s component packer and writes `dist/force-owner-crown.wasm`. The tests use Python 3 and temporary in-memory SQLite tables.

The Windows runtime smoke test for v1.0.0 loaded the packaged component with simulated channels and a synthetic SQLite cache. It checked the gold SVG, a second server with a different owner, a DM, a return to the first server and the absence of message-header decorations. Live Discord rendering remains unverified.
