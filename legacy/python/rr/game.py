"""
Main game logic for the Russian Roulette game.
"""
import random
import time
import datetime

from rr.ui import dramatic_print
from rr.utils import clear_screen, play_sound
from rr.settings import SETTINGS, save_settings
from rr.stats import STATS, save_stats, update_player_stats
from rr.events import special_event_enabled, trigger_special_event
from rr.animations import (
    show_spin, show_click, show_gunshot, show_win,
    show_death, show_tournament_win, show_special_event,
    show_round_start
)

def russian_roulette(mode="classic"):
    """Main game function with different modes."""
    global STATS
    
    clear_screen()
    
    # Update game stats
    STATS["games_played"] += 1
    STATS["last_played"] = datetime.datetime.now().strftime("%Y-%m-%d %H:%M:%S")
    save_stats()
    
    # Determine bullet count based on mode and difficulty
    if mode == "classic":
        if SETTINGS["difficulty"] == "easy":
            bullet_count = 1
        elif SETTINGS["difficulty"] == "normal":
            bullet_count = 1
        else:  # hard
            bullet_count = 2
        dramatic_print(f"CLASSIC MODE: {bullet_count} bullet(s) in the cylinder!", 0.05)
    elif mode == "hard":
        if SETTINGS["difficulty"] == "easy":
            bullet_count = random.randint(1, 2)
        elif SETTINGS["difficulty"] == "normal":
            bullet_count = random.randint(1, 3)
        else:  # hard
            bullet_count = random.randint(2, 4)
        dramatic_print(f"HARD MODE: {bullet_count} bullet(s) in the cylinder!", 0.05)
    elif mode == "tournament":
        dramatic_print("TOURNAMENT MODE: Multiple rounds with scoring!", 0.05)
        return tournament_mode()
    
    time.sleep(SETTINGS["dramatic_pause"] * 0.5)
    dramatic_print("Players take turns to pull the trigger. Good luck!\n", 0.03)
    time.sleep(SETTINGS["dramatic_pause"])

    # Get number of players
    while True:
        try:
            players_count = int(input(f"Enter the number of players (1-{SETTINGS['cylinder_size']}): "))
            if 1 <= players_count <= SETTINGS["cylinder_size"]:
                break
            else:
                print(f"Please enter a number between 1 and {SETTINGS['cylinder_size']}.")
        except ValueError:
            print("Please enter a valid number.")
    
    # Get player names
    player_names = []
    for i in range(players_count):
        # Use saved names if available
        default_name = SETTINGS["player_names"][i] if i < len(SETTINGS["player_names"]) else f"Player {i+1}"
        name = input(f"Enter name for Player {i+1} [{default_name}]: ")
        player_names.append(name if name.strip() else default_name)
    
    # Save player names for future games
    SETTINGS["player_names"] = player_names
    save_settings()
    
    clear_screen()
    dramatic_print("Loading the revolver...", 0.05)
    time.sleep(SETTINGS["dramatic_pause"])

    # Initialize the chamber with bullets
    chamber_size = SETTINGS["cylinder_size"]
    chamber = [False] * chamber_size
    bullet_positions = random.sample(range(chamber_size), bullet_count)
    for pos in bullet_positions:
        chamber[pos] = True
    
    current_chamber = 0  # Start with the first chamber
    current_player = 0   # Start with the first player
    
    # Track shots survived per player
    shots_survived = {name: 0 for name in player_names}
    
    dramatic_print("\nThe game begins!", 0.05)
    time.sleep(SETTINGS["dramatic_pause"] * 0.5)
    
    rounds_played = 0
    
    # Players still in the game
    active_players = player_names.copy()
    
    while True:
        player_name = active_players[current_player]
        dramatic_print(f"\n{player_name}'s turn.", 0.05)
        
        # For Single-player mode, show round count
        if len(active_players) == 1:
            dramatic_print(f"Round {rounds_played + 1}", 0.03)
        
        # Check for special event before the shot
        special_event_triggered = False
        if rounds_played > 0 and special_event_enabled():
            special_event_name = ""
            special_event_result = trigger_special_event(
                player_name, chamber, current_chamber, shots_survived[player_name]
            )
            
            # Get event name for animation
            if "result" in special_event_result:
                if special_event_result["result"] == "skip":
                    special_event_name = "RUSSIAN MERCY"
                elif special_event_result["result"] == "swap":
                    special_event_name = "PLAYER SWAP" 
                elif special_event_result["result"] == "death" or special_event_result["result"] == "survived":
                    special_event_name = "DOUBLE SHOT"
            
            # Show animation for the special event
            try:
                show_special_event(special_event_name)
            except Exception:
                pass
                
            special_event_triggered = True
            
            # Handle event outcomes
            if special_event_result["result"] == "skip":
                dramatic_print(f"{player_name} gets to skip this turn!", 0.05)
                current_player = (current_player + 1) % len(active_players)
                continue
            elif special_event_result["result"] == "death":
                chamber = special_event_result["chamber"]
                current_chamber = special_event_result["current_chamber"]
                
                try:
                    show_gunshot()
                except Exception:
                    dramatic_print("BANG!", 0.1)
                
                play_sound("bang")
                time.sleep(0.5)
                dramatic_print(f"{player_name} has been shot!", 0.05)
                
                # Show death animation
                try:
                    show_death(player_name)
                except Exception:
                    pass
                    
                # Update stats
                STATS["deaths"] += 1
                update_player_stats(player_name, survived=False, shots_survived=shots_survived[player_name])
                
                # Remove player from active players
                active_players.remove(player_name)
                
                # If only one player remains, they're the winner
                if len(active_players) == 1 and players_count > 1:
                    winner = active_players[0]
                    dramatic_print(f"\n{winner} is the last one standing!", 0.05)
                    
                    # Show win animation
                    try:
                        show_win(winner)
                    except Exception:
                        pass
                        
                    play_sound("win")
                    update_player_stats(winner, survived=True, shots_survived=shots_survived[winner])
                # If more than one player remains
                elif len(active_players) > 1:
                    dramatic_print(f"\nSurvivors: {', '.join(active_players)}", 0.05)
                    for survivor in active_players:
                        update_player_stats(survivor, survived=True, shots_survived=shots_survived[survivor])
                break
            elif special_event_result["result"] == "survived":
                chamber = special_event_result["chamber"]
                current_chamber = special_event_result["current_chamber"]
                dramatic_print("You survived the special event!", 0.05)
                
                # Show click animation
                try:
                    show_click()
                except Exception:
                    pass
                
                shots_survived[player_name] += 1
                if "bonus_survival" in special_event_result:
                    shots_survived[player_name] += special_event_result["bonus_survival"]
                STATS["survivals"] += 1
                current_player = (current_player + 1) % len(active_players)
                input("\nPress Enter to continue...")
                clear_screen()
                continue
            elif special_event_result["result"] == "swap" and len(active_players) > 1:
                dramatic_print(f"{player_name} can choose to swap with another player.", 0.05)
                print("\nAvailable players:")
                for i, p in enumerate(active_players):
                    if p != player_name:
                        print(f"{i+1}. {p}")
                
                while True:
                    try:
                        choice = int(input("\nEnter player number to swap with (or 0 to cancel): "))
                        if choice == 0:
                            dramatic_print("No swap. Continuing with your turn.", 0.03)
                            break
                        elif 1 <= choice <= len(active_players):
                            swap_player = active_players[choice - 1]
                            if swap_player != player_name:
                                dramatic_print(f"{player_name} passes the gun to {swap_player}!", 0.05)
                                player_name = swap_player
                                current_player = active_players.index(swap_player)
                                break
                            else:
                                print("You can't swap with yourself.")
                        else:
                            print("Invalid player number.")
                    except ValueError:
                        print("Please enter a valid number.")
            
            # Update chamber and position if modified by event
            chamber = special_event_result["chamber"]
            current_chamber = special_event_result["current_chamber"]
        
        # If not a special event or after handling event, proceed with normal turn
        if not special_event_triggered or special_event_result["result"] == "continue" or special_event_result["result"] == "swap":
            input("Press Enter to pull the trigger...")
            
            dramatic_print("Spinning the cylinder...", 0.03)
            play_sound("spin")
            
            # Show spinning animation
            try:
                show_spin()
            except Exception:
                time.sleep(1)
            
            dramatic_print("Placing the gun to your head...", 0.03)
            time.sleep(1)
            dramatic_print("Pulling the trigger...", 0.03)
            time.sleep(2)
            
            # Update stats
            STATS["shots_fired"] += 1
            rounds_played += 1
            
            # Check if the current chamber has a bullet
            if chamber[current_chamber]:
                # Show gunshot animation
                try:
                    show_gunshot()
                except Exception:
                    dramatic_print("BANG!", 0.1)
                
                play_sound("bang")
                time.sleep(0.5)
                dramatic_print(f"{player_name} has been shot!", 0.05)
                
                # Show death animation
                try:
                    show_death(player_name)
                except Exception:
                    pass
                
                # Update stats
                STATS["deaths"] += 1
                update_player_stats(player_name, survived=False, shots_survived=shots_survived[player_name])
                
                # Remove player from active players
                active_players.remove(player_name)
                
                # Adjust current_player index if necessary
                if current_player >= len(active_players):
                    current_player = 0
                
                # If only one player remains, they're the winner
                if len(active_players) == 1 and players_count > 1:
                    winner = active_players[0]
                    dramatic_print(f"\n{winner} is the last one standing!", 0.05)
                    
                    # Show win animation
                    try:
                        show_win(winner)
                    except Exception:
                        pass
                    
                    play_sound("win")
                    update_player_stats(winner, survived=True, shots_survived=shots_survived[winner])
                # If more than one player remains
                elif len(active_players) > 1:
                    dramatic_print(f"\nSurvivors: {', '.join(active_players)}", 0.05)
                    for survivor in active_players:
                        update_player_stats(survivor, survived=True, shots_survived=shots_survived[survivor])
                # If no players remain (should only happen in special cases)
                elif len(active_players) == 0:
                    dramatic_print("\nAll players have been eliminated!", 0.05)
                break
            else:
                # Show click animation
                try:
                    show_click()
                except Exception:
                    dramatic_print("Click... You survived this round.", 0.05)
                
                play_sound("click")
                shots_survived[player_name] += 1
                STATS["survivals"] += 1
                
                # Move to the next chamber
                current_chamber = (current_chamber + 1) % chamber_size
                
                # Move to the next player
                current_player = (current_player + 1) % len(active_players)
        
        input("\nPress Enter to continue...")
        clear_screen()

    # Save statistics
    save_stats()
    
    dramatic_print("\nGame over. Thanks for playing!", 0.05)
    time.sleep(1)
    
    # Return to main menu
    input("\nPress Enter to return to the main menu...")

def tournament_mode():
    """Tournament mode with multiple rounds and scoring."""
    clear_screen()
    dramatic_print("TOURNAMENT MODE", 0.05)
    
    # Get number of players
    while True:
        try:
            players_count = int(input("Enter the number of players (2-6): "))
            if 2 <= players_count <= 6:
                break
            else:
                print("Please enter a number between 2 and 6.")
        except ValueError:
            print("Please enter a valid number.")
    
    # Get player names and initialize scores
    player_names = []
    scores = {}
    for i in range(players_count):
        name = input(f"Enter name for Player {i+1}: ")
        player_name = name if name.strip() else f"Player {i+1}"
        player_names.append(player_name)
        scores[player_name] = 0
    
    # Get number of rounds
    while True:
        try:
            rounds = int(input("Enter the number of rounds (1-5): "))
            if 1 <= rounds <= 5:
                break
            else:
                print("Please enter a number between 1 and 5.")
        except ValueError:
            print("Please enter a valid number.")
    
    # Play rounds
    for round_num in range(1, rounds + 1):
        clear_screen()
        
        # Show round start animation
        try:
            show_round_start(round_num, rounds)
        except Exception:
            dramatic_print(f"ROUND {round_num} of {rounds}", 0.05)
        
        time.sleep(1)
        
        # Initialize the chamber with one bullet
        chamber = [False] * 6
        bullet_position = random.randint(0, 5)
        chamber[bullet_position] = True
        
        current_chamber = 0
        surviving_players = player_names.copy()
        player_index = 0
        
        dramatic_print("\nRound begins!", 0.05)
        
        while len(surviving_players) > 1:
            player_name = surviving_players[player_index]
            dramatic_print(f"\n{player_name}'s turn.", 0.05)
            input("Press Enter to pull the trigger...")
            
            dramatic_print("Spinning the cylinder...", 0.03)
            play_sound("spin")
            
            # Show spinning animation
            try:
                show_spin()
            except Exception:
                time.sleep(0.5)
                
            dramatic_print("Pulling the trigger...", 0.03)
            time.sleep(1)
            
            # Check if the current chamber has the bullet
            if chamber[current_chamber]:
                # Show gunshot animation
                try:
                    show_gunshot()
                except Exception:
                    dramatic_print("BANG!", 0.1)
                    
                play_sound("bang")
                
                # Show death animation
                try:
                    show_death(player_name)
                except Exception:
                    dramatic_print(f"{player_name} has been eliminated this round!", 0.05)
                
                surviving_players.remove(player_name)
                if len(surviving_players) == 1:
                    winner = surviving_players[0]
                    scores[winner] += 1
                    
                    # Show win animation
                    try:
                        show_win(winner)
                    except Exception:
                        dramatic_print(f"\n{winner} wins this round!", 0.05)
                    
                    play_sound("win")
                    break
                # Adjust player index if necessary
                if player_index >= len(surviving_players):
                    player_index = 0
            else:
                # Show click animation
                try:
                    show_click()
                except Exception:
                    dramatic_print("Click... Survived!", 0.05)
                
                play_sound("click")
                # Move to the next player
                player_index = (player_index + 1) % len(surviving_players)
            
            # Move to the next chamber
            current_chamber = (current_chamber + 1) % 6
            
            input("\nPress Enter to continue...")
            clear_screen()
            
        # Display round results
        dramatic_print("\nRound Results:", 0.05)
        for player, score in scores.items():
            print(f"{player}: {score} points")
        
        input("\nPress Enter to continue to the next round...")
    
    # Final results
    clear_screen()
    dramatic_print("TOURNAMENT FINAL RESULTS", 0.05)
    print("\nFinal Scores:")
    
    # Sort players by score
    sorted_players = sorted(scores.items(), key=lambda x: x[1], reverse=True)
    
    for rank, (player, score) in enumerate(sorted_players, 1):
        print(f"{rank}. {player}: {score} points")
    
    # Announce the winner
    winner, _ = sorted_players[0]
    
    # Show tournament win animation
    try:
        show_tournament_win(winner)
    except Exception:
        dramatic_print(f"\n{winner} is the tournament champion!", 0.05)
    
    input("\nPress Enter to return to the main menu...")
