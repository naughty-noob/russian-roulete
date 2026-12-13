import random
import time
import os

def clear_screen():
    """Clear the terminal screen."""
    os.system('cls' if os.name == 'nt' else 'clear')

def dramatic_print(message, delay=0.03):
    """Print text with a dramatic effect."""
    for char in message:
        print(char, end='', flush=True)
        time.sleep(delay)
    print()

def russian_roulette():
    clear_screen()
    dramatic_print("Welcome to Russian Roulette!", 0.05)
    time.sleep(0.5)
    dramatic_print("There is a revolver with one bullet in a six-chamber cylinder.", 0.03)
    time.sleep(0.5)
    dramatic_print("Players take turns to pull the trigger. Good luck!\n", 0.03)
    time.sleep(1)

    # Get number of players
    while True:
        try:
            players_count = int(input("Enter the number of players (1-6): "))
            if 1 <= players_count <= 6:
                break
            else:
                print("Please enter a number between 1 and 6.")
        except ValueError:
            print("Please enter a valid number.")
    
    # Get player names
    player_names = []
    for i in range(players_count):
        name = input(f"Enter name for Player {i+1}: ")
        player_names.append(name if name.strip() else f"Player {i+1}")
    
    clear_screen()
    dramatic_print("Loading the revolver...", 0.05)
    time.sleep(1)

    # Initialize the chamber with one bullet
    chamber = [False] * 6
    bullet_position = random.randint(0, 5)
    chamber[bullet_position] = True
    
    current_chamber = 0  # Start with the first chamber
    current_player = 0   # Start with the first player
    
    dramatic_print("\nThe game begins!", 0.05)
    time.sleep(0.5)
    
    while True:
        player_name = player_names[current_player]
        dramatic_print(f"\n{player_name}'s turn.", 0.05)
        input("Press Enter to pull the trigger...")
        
        dramatic_print("Spinning the cylinder...", 0.03)
        time.sleep(1)
        dramatic_print("Placing the gun to your head...", 0.03)
        time.sleep(1)
        dramatic_print("Pulling the trigger...", 0.03)
        time.sleep(2)
        
        # Check if the current chamber has the bullet
        if chamber[current_chamber]:
            dramatic_print("BANG!", 0.1)
            time.sleep(0.5)
            dramatic_print(f"{player_name} has been shot!", 0.05)
            break
        else:
            dramatic_print("Click... You survived this round.", 0.05)
        
        # Move to the next chamber
        current_chamber = (current_chamber + 1) % 6
        
        # Move to the next player
        current_player = (current_player + 1) % players_count
        
        input("\nPress Enter to continue...")
        clear_screen()

    dramatic_print("\nGame over. Thanks for playing!", 0.05)
    
    # Ask to play again
    play_again = input("\nDo you want to play again? (y/n): ").lower()
    if play_again.startswith('y'):
        russian_roulette()

if __name__ == "__main__":
    try:
        russian_roulette()
    except KeyboardInterrupt:
        print("\n\nGame terminated by user. Goodbye!")