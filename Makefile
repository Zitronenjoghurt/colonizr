.PHONY: check dev native mac win

check:
	rustup target add wasm32-unknown-unknown aarch64-apple-darwin x86_64-pc-windows-gnu
	cargo check -p colonizr-app --target wasm32-unknown-unknown
	cargo check -p colonizr-app --target aarch64-apple-darwin
	cargo check -p colonizr-app --target x86_64-pc-windows-gnu

dev:
	cargo install trunk
	cd app && trunk serve --release --open

native:
	cargo run --release --bin colonizr-app

mac:
	@if [ -z "$(v)" ]; then echo "Error: Version parameter is required. Use 'make mac v=x.y.z'"; exit 1; fi
	cd app && CARGO_TARGET_DIR=../target cargo bundle --target aarch64-apple-darwin --release
	mkdir -p build/macos/v$(v)
	cp -r "target/aarch64-apple-darwin/release/bundle/osx/ColonizR.app" "build/macos/v$(v)/ColonizR v$(v).app"
	codesign --force --deep --sign "https://github.com/Zitronenjoghurt" "build/macos/v$(v)/ColonizR v$(v).app"
	cd build/macos/v$(v) && zip -r colonizr-v$(v)-mac-arm64.zip "ColonizR v$(v).app"
	@echo "MacOS app bundle created and signed"

win:
	@if [ -z "$(v)" ]; then echo "Error: Version parameter is required. Use 'make win v=x.y.z'"; exit 1; fi
	cargo build --target x86_64-pc-windows-gnu --release --bin colonizr-app
	mkdir -p build/windows/v$(v)
	cp target/x86_64-pc-windows-gnu/release/colonizr-app.exe "build/windows/v$(v)/ColonizR v$(v).exe"
	cd build/windows/v$(v) && zip -r colonizr-v$(v)-win-64.zip "ColonizR v$(v).exe"
	@echo "Windows executable built and zipped"