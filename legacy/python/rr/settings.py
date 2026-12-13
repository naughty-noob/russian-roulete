"""
Settings management for the Russian Roulette game.
"""
import os
import json
import time
from rr.utils import clear_screen
from rr.ui import dramatic_print

# Default settings
DEFAULT_SETTINGS = {
    "text_speed": 0.03,
    "dramatic_pause": 1.0,
    "sound_enabled": True,
    "difficulty": "normal",
    "player_names": [],
    "cylinder_size": 6,
    "theme": "classic"
}

# Global settings variable
SETTINGS = DEFAULT_SETTINGS.copy()

def load_settings():
    """Load settings from settings.json file or create default if not exists."""
    global SETTINGS
    try:
        if os.path.exists("settings.json"):
            with open("settings.json", "r") as f:
                loaded_settings = json.load(f)
                # Update with loaded settings but keep defaults for missing keys
                for key, value in loaded_settings.items():
                    if key in SETTINGS:
                        SETTINGS[key] = value
    except Exception as e:
        print(f"Error loading settings: {e}")
        save_settings()  # Create new settings file

def save_settings():
    """Save current settings to settings.json file."""
    try:
        with open("settings.json", "w") as f:
            json.dump(SETTINGS, f, indent=4)
    except Exception as e:
        print(f"Error saving settings: {e}")

def settings_menu():
    """Display and manage settings menu."""
    global SETTINGS
    clear_screen()
    dramatic_print("SETTINGS", 0.05)
    
    while True:
        print("\nCurrent Settings:")
        print(f"1. Text Speed: {SETTINGS['text_speed']}")
        print(f"2. Sound: {'Enabled' if SETTINGS['sound_enabled'] else 'Disabled'}")
        print(f"3. Dramatic Pause: {SETTINGS['dramatic_pause']}s")
        print(f"4. Difficulty: {SETTINGS['difficulty'].capitalize()}")
        print(f"5. Cylinder Size: {SETTINGS['cylinder_size']}")
        print(f"6. Reset to Default")
        print("7. Back to Main Menu")
        
        choice = input("\nEnter your choice (1-7): ")
        
        if choice == "1":
            try:
                speed = float(input("Enter text speed (0.01-0.1, lower is faster): "))
                if 0.01 <= speed <= 0.1:
                    SETTINGS["text_speed"] = speed
                else:
                    print("Please enter a value between 0.01 and 0.1")
            except ValueError:
                print("Please enter a valid number")
        
        elif choice == "2":
            SETTINGS["sound_enabled"] = not SETTINGS["sound_enabled"]
            print(f"Sound {'enabled' if SETTINGS['sound_enabled'] else 'disabled'}")
        
        elif choice == "3":
            try:
                pause = float(input("Enter dramatic pause duration (0.5-3.0 seconds): "))
                if 0.5 <= pause <= 3.0:
                    SETTINGS["dramatic_pause"] = pause
                else:
                    print("Please enter a value between 0.5 and 3.0")
            except ValueError:
                print("Please enter a valid number")
        
        elif choice == "4":
            print("\nDifficulty Levels:")
            print("1. Easy (fewer bullets)")
            print("2. Normal (standard)")
            print("3. Hard (more bullets)")
            
            diff_choice = input("Choose difficulty (1-3): ")
            if diff_choice == "1":
                SETTINGS["difficulty"] = "easy"
            elif diff_choice == "2":
                SETTINGS["difficulty"] = "normal"
            elif diff_choice == "3":
                SETTINGS["difficulty"] = "hard"
            else:
                print("Invalid choice, keeping current setting")
        
        elif choice == "5":
            try:
                size = int(input("Enter cylinder size (6-12): "))
                if 6 <= size <= 12:
                    SETTINGS["cylinder_size"] = size
                else:
                    print("Please enter a value between 6 and 12")
            except ValueError:
                print("Please enter a valid number")
        
        elif choice == "6":
            SETTINGS = DEFAULT_SETTINGS.copy()
            print("Settings reset to default")
        
        elif choice == "7":
            save_settings()
            break
        
        else:
            print("Invalid choice. Please try again.")
        
        save_settings()
        time.sleep(1)
