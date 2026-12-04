#!/usr/bin/env python3
"""Validate generated PNG icons when the host image loader is unavailable."""
import sys
from PIL import Image

width, height, path = sys.argv[1:]
with Image.open(path, formats=("PNG",)) as icon:
    if icon.width > int(width) or icon.height > int(height):
        sys.exit("Icon dimensions exceed the Flatpak limits.")
    icon.verify()
