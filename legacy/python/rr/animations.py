"""
Advanced terminal animations for the Russian Roulette game using Asciimatics.
"""
import random
import time
import sys
from functools import partial

from asciimatics.screen import Screen
from asciimatics.scene import Scene
from asciimatics.particles import Explosion, StarFirework, RingFirework, SerpentFirework
from asciimatics.effects import Print, Stars, Cycle, Mirage, Wipe, RandomNoise
from asciimatics.renderers import FigletText, SpeechBubble, Fire, Rainbow
from asciimatics.exceptions import ResizeScreenError, StopApplication

# Global flag to track if animations are working
ANIMATIONS_WORKING = None

def wrapper(func, *args, **kwargs):
    """
    Screen wrapper to handle terminal resizing and other exceptions.
    With improved error handling.
    """
    global ANIMATIONS_WORKING
    
    try:
        # Only attempt animation if we haven't confirmed they don't work
        if ANIMATIONS_WORKING is not False:
            result = Screen.wrapper(func, catch_interrupt=False, *args, **kwargs)
            # If we got here, animations are working
            ANIMATIONS_WORKING = True
            return result
        return None
    except ResizeScreenError:
        # This is an expected error during resize, try again
        print("Terminal resized, restarting animation...")
        return wrapper(func, *args, **kwargs)
    except StopApplication:
        # Normal exit from animation
        return None
    except Exception as e:
        # Something went wrong with the animation
        if ANIMATIONS_WORKING is None:
            # First time failing, print the error and disable animations
            print(f"\nAnimation error: {e}", file=sys.stderr)
            print("Animations will be disabled for this session.", file=sys.stderr)
            print("Try running in a different terminal or with a larger window size.", file=sys.stderr)
            ANIMATIONS_WORKING = False
        return None


def title_screen(screen):
    """
    Display an animated title screen.
    """
    # Configure the title animations
    effects = [
        Stars(screen, screen.width),
        Print(screen,
              Rainbow(FigletText("RUSSIAN", font="big")),
              y=screen.height // 6 - 4),
        Print(screen,
              Rainbow(FigletText("ROULETTE", font="big")),
              y=screen.height // 6 + 4),
        Print(screen,
              Cycle(
                  FigletText("PRESS ENTER", font="standard"),
                  screen.colours),
              y=screen.height - 10),
        Print(screen,
              FigletText("v2.0", font="small"),
              y=screen.height - 3,
              x=screen.width - 20),
    ]
    
    # Create the scene
    screen.play([Scene(effects, 500)], stop_on_resize=True, repeat=False)


def gunshot_animation(screen):
    """
    Display a dramatic gunshot animation with explosion effects.
    """
    center_x = screen.width // 2
    center_y = screen.height // 2
    
    # Configure the gunshot animations
    effects = [
        RandomNoise(screen, 5),
        Explosion(screen, center_x, center_y, 30, 8, colours=[Screen.COLOUR_RED]),
        StarFirework(screen, center_x, center_y, 30, start_frame=10, colours=[Screen.COLOUR_RED, Screen.COLOUR_RED, Screen.COLOUR_YELLOW]),
        StarFirework(screen, center_x - 10, center_y - 5, 20, start_frame=10, colours=[Screen.COLOUR_RED]),
        StarFirework(screen, center_x + 10, center_y + 5, 20, start_frame=10, colours=[Screen.COLOUR_RED]),
        Print(screen,
              FigletText("BANG!", font="big"),
              y=center_y - 5,
              colour=Screen.COLOUR_RED,
              bg=Screen.COLOUR_BLACK),
    ]
    
    # Create the scene
    screen.play([Scene(effects, 40)], stop_on_resize=True, repeat=False)


def click_animation(screen):
    """
    Display an animation for an empty chamber click.
    """
    center_x = screen.width // 2
    center_y = screen.height // 2
    
    # Configure the click animations
    effects = [
        Print(screen,
              FigletText("CLICK", font="standard"),
              y=center_y,
              colour=Screen.COLOUR_WHITE,
              bg=Screen.COLOUR_BLACK),
    ]
    
    # Create the scene with a short duration
    screen.play([Scene(effects, 20)], stop_on_resize=True, repeat=False)


def spin_animation(screen):
    """
    Display an animation for spinning the revolver cylinder.
    """
    center_y = screen.height // 2
    
    # Define the spinning cylinder frames
    spin_frames = [
        "  ___  ",
        " /   \\ ",
        "|  O  |",
        " \\_1_/ ",
        "       ",

        "  ___  ",
        " /   \\ ",
        "|   O |",
        " \\_2_/ ",
        "       ",

        "  ___  ",
        " /   \\ ",
        "|    O|",
        " \\_3_/ ",
        "       ",

        "  ___  ",
        " /   \\ ",
        "|O    |",
        " \\_4_/ ",
        "       ",

        "  ___  ",
        " /   \\ ",
        "| O   |",
        " \\_5_/ ",
        "       ",

        "  ___  ",
        " /   \\ ",
        "|  O  |",
        " \\_6_/ ",
        "       ",
    ]
    
    # Show the spinning animation
    for _ in range(3):  # Repeat the animation several times
        for frame in spin_frames:
            screen.clear()
            screen.print_at(frame, screen.width // 2 - 3, center_y - 2)
            screen.refresh()
            time.sleep(0.1)


def win_animation(screen):
    """
    Display a victory animation.
    """
    center_x = screen.width // 2
    center_y = screen.height // 2
    
    # Configure the win animations
    effects = [
        Stars(screen, screen.width),
        RingFirework(screen, center_x, center_y, 30, start_frame=0, colours=[Screen.COLOUR_GREEN, Screen.COLOUR_CYAN]),
        RingFirework(screen, center_x - 20, center_y - 10, 20, start_frame=10, colours=[Screen.COLOUR_YELLOW, Screen.COLOUR_CYAN]),
        RingFirework(screen, center_x + 20, center_y + 10, 20, start_frame=20, colours=[Screen.COLOUR_MAGENTA, Screen.COLOUR_CYAN]),
        Print(screen,
              Rainbow(FigletText("WINNER!", font="big")),
              y=center_y - 5),
    ]
    
    # Create the scene
    screen.play([Scene(effects, 100)], stop_on_resize=True, repeat=False)


def death_screen(screen, player_name):
    """
    Display a dramatic death screen with the player's name.
    """
    center_y = screen.height // 2
    
    # Configure the death animations
    effects = [
        Cycle(screen,
              FigletText(f"{player_name} DIED", font="standard"),
              y=center_y,
              colour_map=list(range(14, 2, -1) + [1])),
        Print(screen,
              Fire(screen.width // 2, 10, screen.colours),
              y=screen.height - 15,
              x=screen.width // 4),
    ]
    
    # Create the scene
    screen.play([Scene(effects, 80)], stop_on_resize=True, repeat=False)


def tournament_win_animation(screen, player_name):
    """
    Display an elaborate tournament victory animation.
    """
    center_x = screen.width // 2
    center_y = screen.height // 2
    
    # Configure the championship animations
    effects = [
        Stars(screen, screen.width // 2),
        SerpentFirework(screen, center_x, center_y, 40, start_frame=0, colours=[Screen.COLOUR_YELLOW, Screen.COLOUR_WHITE]),
        SerpentFirework(screen, center_x - 30, center_y, 30, start_frame=20, colours=[Screen.COLOUR_CYAN, Screen.COLOUR_WHITE]),
        SerpentFirework(screen, center_x + 30, center_y, 30, start_frame=40, colours=[Screen.COLOUR_GREEN, Screen.COLOUR_WHITE]),
        Print(screen,
              Rainbow(FigletText("CHAMPION", font="big")),
              y=center_y - 6),
        Print(screen,
              SpeechBubble(f"{player_name} is the tournament champion!"),
              y=center_y + 6),
    ]
    
    # Create the scene
    screen.play([Scene(effects, 150)], stop_on_resize=True, repeat=False)


def dramatic_choice_animation(screen, message):
    """
    Display a dramatic choice animation with pulsing text.
    """
    center_y = screen.height // 2
    
    # Configure the choice animations
    effects = [
        Mirage(
            screen,
            FigletText(message, font="standard"),
            center_y,
            Screen.COLOUR_GREEN,
            start_frame=0,
            stop_frame=100
        ),
    ]
    
    # Create the scene
    screen.play([Scene(effects, 50)], stop_on_resize=True, repeat=False)


def special_event_animation(screen, event_name):
    """
    Display an animation for special events.
    """
    # Configure the special event animation
    effects = [
        Print(screen,
              Rainbow(FigletText("SPECIAL", font="standard")),
              y=screen.height // 4),
        Print(screen,
              Rainbow(FigletText("EVENT", font="standard")),
              y=screen.height // 4 + 6),
        Print(screen,
              FigletText(event_name, font="small"),
              y=screen.height // 2 + 4,
              colour=Screen.COLOUR_YELLOW),
        Wipe(screen, start_frame=50),
    ]
    
    # Create the scene
    screen.play([Scene(effects, 70)], stop_on_resize=True, repeat=False)


def round_start_animation(screen, round_num, max_rounds):
    """
    Display an animation for the start of a tournament round.
    """
    # Configure the round start animation
    effects = [
        Print(screen,
              FigletText(f"ROUND {round_num}", font="big"),
              y=screen.height // 3,
              colour=Screen.COLOUR_YELLOW),
        Print(screen,
              FigletText(f"OF {max_rounds}", font="standard"),
              y=screen.height // 3 + 8),
    ]
    
    # Create the scene
    screen.play([Scene(effects, 50)], stop_on_resize=True, repeat=False)


def game_over_animation(screen):
    """
    Display a game over animation.
    """
    # Configure the game over animation
    effects = [
        Print(screen,
              FigletText("GAME OVER", font="banner"),
              y=screen.height // 3,
              colour=Screen.COLOUR_RED),
        Print(screen,
              Fire(screen.width // 2, 8, screen.colours),
              y=screen.height // 3 + 8,
              x=screen.width // 4),
    ]
    
    # Create the scene
    screen.play([Scene(effects, 100)], stop_on_resize=True, repeat=False)


# Check if we can run an animation at startup
def test_animation():
    """Run a simple test animation to verify animations work."""
    global ANIMATIONS_WORKING
    try:
        ANIMATIONS_WORKING = None  # Reset to unknown
        def _test(screen):
            screen.print_at("Testing animations...", 0, 0)
            screen.refresh()
            time.sleep(0.1)
        Screen.wrapper(_test, catch_interrupt=False)
        ANIMATIONS_WORKING = True
        print("Animations are working correctly!")
        return True
    except Exception as e:
        ANIMATIONS_WORKING = False
        print(f"\nAnimation test failed: {e}")
        print("Animations will be disabled. Try using a different terminal or larger window.")
        return False


# Wrapper functions for easy calling from the main game
def show_title_screen():
    """Show the animated title screen."""
    if ANIMATIONS_WORKING is None:
        test_animation()
    
    if not wrapper(title_screen) and ANIMATIONS_WORKING:
        print("\nTitle animation failed. You may need a larger terminal window.")
    
def show_gunshot():
    """Show the gunshot animation."""
    wrapper(gunshot_animation)
    
def show_click():
    """Show the empty chamber click animation."""
    wrapper(click_animation)
    
def show_spin():
    """Show the cylinder spinning animation."""
    wrapper(spin_animation)
    
def show_win(player_name=""):
    """Show the win animation."""
    wrapper(win_animation)
    
def show_death(player_name):
    """Show the death animation."""
    wrapper(partial(death_screen, player_name=player_name))
    
def show_tournament_win(player_name):
    """Show the tournament win animation."""
    wrapper(partial(tournament_win_animation, player_name=player_name))
    
def show_dramatic_choice(message):
    """Show a dramatic choice animation."""
    wrapper(partial(dramatic_choice_animation, message=message))
    
def show_special_event(event_name):
    """Show a special event animation."""
    wrapper(partial(special_event_animation, event_name=event_name))
    
def show_round_start(round_num, max_rounds):
    """Show a round start animation."""
    wrapper(partial(round_start_animation, round_num=round_num, max_rounds=max_rounds))
    
def show_game_over():
    """Show the game over animation."""
    wrapper(game_over_animation) 