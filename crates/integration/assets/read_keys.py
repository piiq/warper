"""Print legacy input bytes in hex without enabling the Kitty keyboard protocol."""

import sys
import termios
import tty

# Put terminal in raw mode
old_settings = termios.tcgetattr(sys.stdin)
try:
    tty.setraw(sys.stdin.fileno())
    print("Ready. Press Escape, Shift+Enter, Enter, then Ctrl+C")
    sys.stdout.flush()

    while True:
        char = sys.stdin.read(1)
        byte_val = ord(char)

        print(f"\nReceived byte: 0x{byte_val:02x} ({chr(byte_val) if 32 <= byte_val < 127 else repr(chr(byte_val))})")
        sys.stdout.flush()

        # Exit on Ctrl+C
        if byte_val == 3:
            break
finally:
    termios.tcsetattr(sys.stdin, termios.TCSADRAIN, old_settings)
    print("\nDone!")
