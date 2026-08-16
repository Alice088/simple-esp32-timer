run:
	cargo build
	espflash flash --monitor target/xtensa-esp32-none-elf/debug/n1
go:
	espflash flash --monitor target/xtensa-esp32-none-elf/debug/n1