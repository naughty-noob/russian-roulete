"""
Simplified animations for the Russian Roulette game.
These animations use only basic terminal capabilities and should work on any system.
"""
import time
import os
import random
from rr.utils import clear_screen

# ASCII art for different game events
REVOLVER_ASCII = """
   .---.
  /     \\
 | () () |
  \  ^  /
   '---'
"""

BANG_ASCII = """
   .     '     ,
     _________
  _ /_|_____|_\\ _
    '. \   / .'
      '.\ /.'
        '.'
    *  BANG!  *
"""

CLICK_ASCII = """
   .---------.
  /           \\
 |   *click*   |
  \           /
   '---------'
"""

WIN_ASCII = """
 \\o/ WINNER! \\o/
  |           |
 / \\         / \\
"""

DEATH_ASCII = """
    _____
   /     \\
  | R.I.P |
  |       |
 /|       |\\
"""

SPIN_FRAMES = [
    """
    /---\\
   |  1  |
    \\---/
    """,
    """
    /---\\
   |  2  |
    \\---/
    """,
    """
    /---\\
   |  3  |
    \\---/
    """,
    """
    /---\\
   |  4  |
    \\---/
    """,
    """
    /---\\
   |  5  |
    \\---/
    """,
    """
    /---\\
   |  6  |
    \\---/
    """,
]

TITLE_ASCII = """
 ____  _   _ ____ ____ ___    _    _   _ 
|  _ \\| | | / ___/ ___|_ _|  / \\  | \\ | |
| |_) | | | \\___ \\___ \\| |  / _ \\ |  \\| |
|  _ <| |_| |___) |__) | | / ___ \\| |\\  |
|_| \\_\\\\___/|____/____/___/_/   \\_\\_| \\_|
                                         
 ____   ___  _   _ _     _____ _____ _____ _____ 
|  _ \\ / _ \\| | | | |   | ____|_   _|_   _| ____|
| |_) | | | | | | | |   |  _|   | |   | | |  _|  
|  _ <| |_| | |_| | |___| |___  | |   | | | |___ 
|_| \\_\\\\___/ \\___/|_____|_____| |_|   |_| |_____|
                                                 
"""

SPECIAL_EVENT_ASCII = """
 *  *  *  *  *  *  *  *
 *                    *
 *   SPECIAL EVENT!   *
 *                    *
 *  *  *  *  *  *  *  *
"""

# Animation functions
def animate_text(text, delay=0.05):
    """Simple animation that types out text character by character."""
    for char in text:
        print(char, end='', flush=True)
        time.sleep(delay)
    print()

def print_centered(text):
    """Print text centered in terminal."""
    terminal_width = os.get_terminal_size().columns
    lines = text.split('\n')
    for line in lines:
        padding = (terminal_width - len(line)) // 2
        print(' ' * padding + line)

def simple_frame_animation(frames, repetitions=1, delay=0.2):
    """Display a series of frames with a delay between them."""
    for _ in range(repetitions):
        for frame in frames:
            clear_screen()
            print_centered(frame)
            time.sleep(delay)

def show_title():
    """Display the title screen."""
    clear_screen()
    print_centered(TITLE_ASCII)
    animate_text("\nPress Enter to continue...", 0.03)

def show_gun():
    """Display the gunshot animation."""
    clear_screen()
    print_centered(BANG_ASCII)
    time.sleep(1)

def show_empty_chamber():
    """Display the empty chamber animation."""
    clear_screen()
    print_centered(CLICK_ASCII)
    time.sleep(0.5)

def show_cylinder_spin():
    """Display the spinning cylinder animation."""
    simple_frame_animation(SPIN_FRAMES, repetitions=2)
    
def show_victory(player_name):
    """Display a victory animation."""
    clear_screen()
    print_centered(WIN_ASCII)
    print_centered(f"{player_name} WINS!")
    time.sleep(1)

def show_player_death(player_name):
    """Display a death animation."""
    clear_screen()
    print_centered(DEATH_ASCII)
    print_centered(f"{player_name} DIED")
    time.sleep(1)

def show_special_event(event_name):
    """Display a special event announcement."""
    clear_screen()
    print_centered(SPECIAL_EVENT_ASCII)
    print_centered(event_name)
    time.sleep(1)

def show_round(round_num, max_rounds):
    """Display round information."""
    clear_screen()
    print_centered(f"ROUND {round_num} OF {max_rounds}")
    time.sleep(1)

def show_game_finished():
    """Display game over message."""
    clear_screen()
    print_centered("GAME OVER")
    time.sleep(1)

# Test function
def test_simple_animations():
    """Run a test of the simple animations."""
    try:
        print("Testing simple animations...")
        clear_screen()
        print_centered("Simple animations test")
        time.sleep(1)
        return True
    except Exception as e:
        print(f"Simple animation test failed: {e}")
        return False 