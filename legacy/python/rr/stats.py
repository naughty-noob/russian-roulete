"""
Statistics tracking for the Russian Roulette game.
"""
import os
import json
from rr.utils import clear_screen
from rr.ui import dramatic_print

# Stats structure
STATS = {
    "games_played": 0,
    "shots_fired": 0,
    "deaths": 0,
    "survivals": 0,
    "longest_survival": 0,
    "players": {},
    "last_played": None
}

def load_stats():
    """Load statistics from stats.json file or create default if not exists."""
    global STATS
    try:
        if os.path.exists("stats.json"):
            with open("stats.json", "r") as f:
                loaded_stats = json.load(f)
                # Update with loaded stats but keep defaults for missing keys
                for key, value in loaded_stats.items():
                    if key in STATS:
                        STATS[key] = value
    except Exception as e:
        print(f"Error loading statistics: {e}")
        save_stats()  # Create new stats file

def save_stats():
    """Save current statistics to stats.json file."""
    try:
        with open("stats.json", "w") as f:
            json.dump(STATS, f, indent=4)
    except Exception as e:
        print(f"Error saving statistics: {e}")

def update_player_stats(player_name, survived=True, shots_survived=0):
    """Update statistics for a specific player."""
    global STATS
    
    if player_name not in STATS["players"]:
        STATS["players"][player_name] = {
            "games": 0,
            "wins": 0,
            "deaths": 0,
            "shots_survived": 0,
            "longest_survival": 0
        }
    
    STATS["players"][player_name]["games"] += 1
    
    if survived:
        STATS["players"][player_name]["wins"] += 1
    else:
        STATS["players"][player_name]["deaths"] += 1
    
    STATS["players"][player_name]["shots_survived"] += shots_survived
    
    if shots_survived > STATS["players"][player_name]["longest_survival"]:
        STATS["players"][player_name]["longest_survival"] = shots_survived
    
    if shots_survived > STATS["longest_survival"]:
        STATS["longest_survival"] = shots_survived
    
    save_stats()

def show_statistics():
    """Display game statistics."""
    clear_screen()
    dramatic_print("GAME STATISTICS", 0.05)
    
    if STATS["games_played"] == 0:
        print("\nNo games have been played yet.")
        input("\nPress Enter to return to the main menu...")
        return
    
    print(f"\nTotal Games Played: {STATS['games_played']}")
    print(f"Total Shots Fired: {STATS['shots_fired']}")
    print(f"Total Deaths: {STATS['deaths']}")
    print(f"Longest Survival: {STATS['longest_survival']} shots")
    
    if STATS["last_played"]:
        print(f"Last Played: {STATS['last_played']}")
    
    if STATS["players"]:
        dramatic_print("\nPlayer Statistics:", 0.03)
        
        # Sort players by wins
        sorted_players = sorted(STATS["players"].items(), 
                                key=lambda x: (x[1]["wins"], x[1]["shots_survived"]), 
                                reverse=True)
        
        for player_name, player_stats in sorted_players:
            survival_rate = 0
            if player_stats["games"] > 0:
                survival_rate = (player_stats["wins"] / player_stats["games"]) * 100
            
            print(f"\n{player_name}:")
            print(f"  Games: {player_stats['games']}")
            print(f"  Wins: {player_stats['wins']}")
            print(f"  Deaths: {player_stats['deaths']}")
            print(f"  Survival Rate: {survival_rate:.1f}%")
            print(f"  Shots Survived: {player_stats['shots_survived']}")
            print(f"  Longest Survival: {player_stats['longest_survival']} shots")
    
    input("\nPress Enter to return to the main menu...")
