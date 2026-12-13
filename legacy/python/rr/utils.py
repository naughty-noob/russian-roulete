"""
Utility functions for the Russian Roulette game.
"""
import os
import time
import sys

# Add sound effects (will only work if pygame is installed)
SOUND_ENABLED = False
try:
    import pygame
    SOUND_ENABLED = True
except ImportError:
    pass

# Initialize sound system if available
if SOUND_ENABLED:
    pygame.mixer.init()
    
    # Load sound effects
    try:
        SOUNDS = {
            "click": pygame.mixer.Sound("sounds/click.mp3"),
            "bang": pygame.mixer.Sound("sounds/bang.mp3"),
            "spin": pygame.mixer.Sound("sounds/spin.mp3"),
            "win": pygame.mixer.Sound("sounds/win.mp3")
        }
    except:
        # If sound files are not found, disable sound
        SOUND_ENABLED = False

def play_sound(sound_name):
    """Play a sound effect if sound is enabled."""
    if SOUND_ENABLED and sound_name in SOUNDS:
        SOUNDS[sound_name].play()

def clear_screen():
    """Clear the terminal screen."""
    os.system('cls' if os.name == 'nt' else 'clear')

def create_sound_directory():
    """Create a directory for sound files if it doesn't exist."""
    if not os.path.exists("sounds"):
        os.makedirs("sounds")
        print("Created 'sounds' directory. You can add .wav sound files there:")
        print("- click.wav: for empty chamber clicks")
        print("- bang.wav: for when the gun fires")
        print("- spin.wav: for spinning the cylinder")
        print("- win.wav: for when a player wins")

def setup_game():
    """Setup initial game requirements."""
    from rr.settings import load_settings
    from rr.stats import load_stats
    
    create_sound_directory()
    load_settings()
    load_stats()
    
    # Check for pygame installation
    from rr.settings import SETTINGS
    if not SOUND_ENABLED and SETTINGS["sound_enabled"]:
        print("Note: For sound effects, install pygame: pip install pygame")
        time.sleep(2)
