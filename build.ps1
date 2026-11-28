Remove-Item Env:NoDefaultCurrentDirectoryInExePath -ErrorAction SilentlyContinue
cargo build --release @args
