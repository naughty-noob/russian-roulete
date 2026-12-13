"""
Special events functionality for the Russian Roulette game.
"""
import random
import time
from rr.ui import dramatic_print
from rr.utils import play_sound
from rr.settings import SETTINGS

# Try to import animations, but don't fail if they're not available
try:
    from rr.animations import show_click, show_dramatic_choice
    ANIMATIONS_AVAILABLE = True
except ImportError:
    ANIMATIONS_AVAILABLE = False

def special_event_enabled():
    """Check if special events are enabled based on settings difficulty."""
    # Higher chance of events on harder difficulties
    if SETTINGS["difficulty"] == "easy":
        return random.random() < 0.15  # 15% chance
    elif SETTINGS["difficulty"] == "normal":
        return random.random() < 0.25  # 25% chance
    else:  # hard
        return random.random() < 0.35  # 35% chance

def trigger_special_event(player_name, chamber, current_chamber, shots_survived):
    """Trigger a random special event during gameplay."""
    events = [
        "double_shot",
        "chamber_jam",
        "russian_mercy",
        "cylinder_spin",
        "bullet_add",
        "bullet_remove",
        "player_swap",
        "reveal_chamber"
    ]
    
    # Weight events differently based on difficulty
    if SETTINGS["difficulty"] == "easy":
        # More forgiving events in easy mode
        weights = [0.05, 0.15, 0.25, 0.20, 0.05, 0.20, 0.05, 0.05]
    elif SETTINGS["difficulty"] == "normal":
        weights = [0.10, 0.15, 0.15, 0.15, 0.15, 0.15, 0.10, 0.05]
    else:  # hard
        # More challenging events in hard mode
        weights = [0.20, 0.20, 0.05, 0.15, 0.20, 0.05, 0.10, 0.05]
    
    event = random.choices(events, weights=weights)[0]
    
    dramatic_print("\n⚡ SPECIAL EVENT! ⚡", 0.05)
    time.sleep(SETTINGS["dramatic_pause"] * 0.5)
    
    if event == "double_shot":
        # Try to use animated effect if available
        if ANIMATIONS_AVAILABLE:
            try:
                show_dramatic_choice("DOUBLE SHOT")
            except Exception:
                pass
                
        dramatic_print(f"DOUBLE SHOT: {player_name} must pull the trigger twice!", 0.03)
        time.sleep(SETTINGS["dramatic_pause"] * 0.5)
        
        # First shot
        dramatic_print("First shot...", 0.03)
        time.sleep(1)
        dramatic_print("Pulling the trigger...", 0.03)
        time.sleep(1)
        
        if chamber[current_chamber]:
            return {"result": "death", "chamber": chamber, "current_chamber": current_chamber}
        else:
            dramatic_print("Click... First shot survived!", 0.05)
            play_sound("click")
            
            # Try to show click animation
            if ANIMATIONS_AVAILABLE:
                try:
                    show_click()
                except Exception:
                    pass
            
            # Move to the next chamber
            next_chamber = (current_chamber + 1) % len(chamber)
            
            # Second shot
            dramatic_print("Second shot...", 0.03)
            time.sleep(1)
            dramatic_print("Pulling the trigger again...", 0.03)
            time.sleep(1)
            
            if chamber[next_chamber]:
                return {"result": "death", "chamber": chamber, "current_chamber": next_chamber}
            else:
                dramatic_print("Click... Second shot survived!", 0.05)
                play_sound("click")
                
                # Try to show click animation
                if ANIMATIONS_AVAILABLE:
                    try:
                        show_click()
                    except Exception:
                        pass
                        
                return {"result": "survived", "chamber": chamber, "current_chamber": next_chamber, "bonus_survival": 1}
    
    elif event == "chamber_jam":
        # Try to use animated effect if available
        if ANIMATIONS_AVAILABLE:
            try:
                show_dramatic_choice("CHAMBER JAM")
            except Exception:
                pass
                
        dramatic_print("CHAMBER JAM: The cylinder gets stuck!", 0.03)
        # Check current chamber twice
        if chamber[current_chamber]:
            dramatic_print("The jammed cylinder misfires! You're safe for now.", 0.03)
            # Temporarily clear the current chamber
            chamber[current_chamber] = False
            return {"result": "survived", "chamber": chamber, "current_chamber": current_chamber}
        else:
            dramatic_print("The cylinder jams but the chamber was empty anyway.", 0.03)
            return {"result": "survived", "chamber": chamber, "current_chamber": current_chamber}
    
    elif event == "russian_mercy":
        # Try to use animated effect if available
        if ANIMATIONS_AVAILABLE:
            try:
                show_dramatic_choice("RUSSIAN MERCY")
            except Exception:
                pass
                
        dramatic_print("RUSSIAN MERCY: The dealer shows compassion!", 0.03)
        if shots_survived > 2:
            dramatic_print(f"Having survived {shots_survived} shots, you're granted a free pass.", 0.03)
            return {"result": "skip", "chamber": chamber, "current_chamber": current_chamber}
        else:
            dramatic_print("But you haven't proven yourself worthy yet. The game continues.", 0.03)
            return {"result": "continue", "chamber": chamber, "current_chamber": current_chamber}
    
    elif event == "cylinder_spin":
        # Try to use animated effect if available
        if ANIMATIONS_AVAILABLE:
            try:
                show_dramatic_choice("CYLINDER SPIN")
            except Exception:
                pass
                
        dramatic_print("CYLINDER SPIN: The cylinder is fully rotated!", 0.03)
        new_chamber = random.randint(0, len(chamber) - 1)
        dramatic_print("The cylinder spins wildly...", 0.03)
        time.sleep(SETTINGS["dramatic_pause"])
        return {"result": "continue", "chamber": chamber, "current_chamber": new_chamber}
    
    elif event == "bullet_add":
        # Try to use animated effect if available
        if ANIMATIONS_AVAILABLE:
            try:
                show_dramatic_choice("BULLET ADDED")
            except Exception:
                pass
                
        dramatic_print("BULLET ADDED: Another bullet is secretly added to the cylinder!", 0.03)
        # Find an empty chamber to add a bullet
        empty_chambers = [i for i, loaded in enumerate(chamber) if not loaded]
        if empty_chambers:
            new_bullet_pos = random.choice(empty_chambers)
            chamber[new_bullet_pos] = True
            dramatic_print("The game just got more dangerous...", 0.03)
        else:
            dramatic_print("But all chambers are already loaded! Lucky you...", 0.03)
        return {"result": "continue", "chamber": chamber, "current_chamber": current_chamber}
    
    elif event == "bullet_remove":
        # Try to use animated effect if available
        if ANIMATIONS_AVAILABLE:
            try:
                show_dramatic_choice("BULLET REMOVED")
            except Exception:
                pass
                
        dramatic_print("BULLET REMOVED: A bullet is secretly removed from the cylinder!", 0.03)
        # Find a loaded chamber to remove a bullet
        loaded_chambers = [i for i, loaded in enumerate(chamber) if loaded]
        if loaded_chambers:
            remove_bullet_pos = random.choice(loaded_chambers)
            chamber[remove_bullet_pos] = False
            dramatic_print("Your odds just improved...", 0.03)
        else:
            dramatic_print("But there were no bullets to remove! Unlucky...", 0.03)
        return {"result": "continue", "chamber": chamber, "current_chamber": current_chamber}
    
    elif event == "player_swap":
        # Try to use animated effect if available
        if ANIMATIONS_AVAILABLE:
            try:
                show_dramatic_choice("PLAYER SWAP")
            except Exception:
                pass
                
        dramatic_print("PLAYER SWAP: You can force another player to take your turn!", 0.03)
        return {"result": "swap", "chamber": chamber, "current_chamber": current_chamber}
    
    elif event == "reveal_chamber":
        # Try to use animated effect if available
        if ANIMATIONS_AVAILABLE:
            try:
                show_dramatic_choice("CHAMBER REVEAL")
            except Exception:
                pass
                
        dramatic_print("CHAMBER REVEAL: You get a peek at the next chamber!", 0.03)
        next_chamber = (current_chamber + 1) % len(chamber)
        if chamber[next_chamber]:
            dramatic_print("You see that the NEXT chamber contains a bullet!", 0.03)
        else:
            dramatic_print("You see that the NEXT chamber is empty!", 0.03)
        return {"result": "continue", "chamber": chamber, "current_chamber": current_chamber}
    
    # Default fallback
    return {"result": "continue", "chamber": chamber, "current_chamber": current_chamber}
