"""
User interface functions for the Russian Roulette game.
"""
import time
import sys
from rr.utils import clear_screen
from rr.animations import (
    show_title_screen, show_dramatic_choice, 
    show_game_over
)

def dramatic_print(message, delay=None):
    """Print text with a dramatic effect."""
    from rr.settings import SETTINGS
    
    if delay is None:
        delay = SETTINGS["text_speed"]
    
    for char in message:
        print(char, end='', flush=True)
        time.sleep(delay)
    print()

def display_title():
    """Display a stylized title screen."""
    try:
        # Try to use the animated title screen
        show_title_screen()
        # Wait for user to press Enter
        input()
    except Exception as e:
        # Fallback to ASCII art if animation fails
        clear_screen()
        print(f"Animation error: {e}", file=sys.stderr)
        print("""
    ██████╗ ██╗   ██╗███████╗███████╗██╗ █████╗ ███╗   ██╗
    ██╔══██╗██║   ██║██╔════╝██╔════╝██║██╔══██╗████╗  ██║
    ██████╔╝██║   ██║███████╗███████╗██║███████║██╔██╗ ██║
    ██╔══██╗██║   ██║╚════██║╚════██║██║██╔══██║██║╚██╗██║
    ██║  ██║╚██████╔╝███████║███████║██║██║  ██║██║ ╚████║
    ╚═╝  ╚═╝ ╚═════╝ ╚══════╝╚══════╝╚═╝╚═╝  ╚═╝╚═╝  ╚═══╝
                                                           
    ██████╗  ██████╗ ██╗   ██╗██╗     ███████╗████████╗████████╗███████╗
    ██╔══██╗██╔═══██╗██║   ██║██║     ██╔════╝╚══██╔══╝╚══██╔══╝██╔════╝
    ██████╔╝██║   ██║██║   ██║██║     █████╗     ██║      ██║   █████╗  
    ██╔══██╗██║   ██║██║   ██║██║     ██╔══╝     ██║      ██║   ██╔══╝  
    ██║  ██║╚██████╔╝╚██████╔╝███████╗███████╗   ██║      ██║   ███████╗
    ╚═╝  ╚═╝ ╚═════╝  ╚═════╝ ╚══════╝╚══════╝   ╚═╝      ╚═╝   ╚══════╝

      v2.0                                              @arthurp
    """)

def show_instructions():
    """Display game instructions."""
    clear_screen()
    dramatic_print("HOW TO PLAY RUSSIAN ROULETTE", 0.05)
    print("\n1. The game simulates a revolver with a six-chamber cylinder.")
    print("2. Depending on the game mode, one or more chambers will contain bullets.")
    print("3. Players take turns 'pulling the trigger'.")
    print("4. If a player gets the chamber with a bullet, they lose.")
    print("5. The last player standing wins.")
    print("\nGame Modes:")
    print("- Classic Mode: One bullet in the cylinder.")
    print("- Hard Mode: Random number of bullets (1-3).")
    print("- Tournament Mode: Multiple rounds with scoring system.")
    
    try:
        show_dramatic_choice("READY TO PLAY?")
    except Exception:
        pass
    
    input("\nPress Enter to return to the main menu...")

def main_menu():
    """Display the main menu and handle user choices."""
    from rr.game import russian_roulette, tournament_mode
    from rr.stats import show_statistics
    from rr.settings import settings_menu
    
    display_title()
    dramatic_print("\nWelcome to Russian Roulette - A Game of Chance!", 0.03)
    time.sleep(0.5)
    
    while True:
        clear_screen()
        print("\nMAIN MENU:")
        print("1. Classic Mode (One bullet)")
        print("2. Hard Mode (Random number of bullets)")
        print("3. Tournament Mode (Multiple rounds)")
        print("4. Statistics")
        print("5. Settings")
        print("6. How to Play")
        print("7. Exit Game")
        
        choice = input("\nEnter your choice (1-7): ")
        
        if choice == '1':
            russian_roulette(mode="classic")
        elif choice == '2':
            russian_roulette(mode="hard")
        elif choice == '3':
            russian_roulette(mode="tournament")
        elif choice == '4':
            show_statistics()
        elif choice == '5':
            settings_menu()
        elif choice == '6':
            show_instructions()
        elif choice == '7':
            try:
                show_game_over()
            except Exception:
                dramatic_print("\nThanks for playing! Goodbye!", 0.05)
            finally:
                break
        else:
            print("Invalid choice. Please try again.")
