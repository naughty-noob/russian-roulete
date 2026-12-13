#!/usr/bin/env python3
"""
Russian Roulette - A terminal-based game of chance
Author: @arthurp
Version: 2.0
"""

import argparse
import sys

from rr.utils import setup_game
from rr.ui import main_menu
from rr.animations import test_animation, ANIMATIONS_WORKING

def parse_args():
    """Parse command line arguments."""
    parser = argparse.ArgumentParser(description='Russian Roulette terminal game')
    parser.add_argument('--no-animations', action='store_true', 
                        help='Disable animations (use in case of display issues)')
    parser.add_argument('--demo', action='store_true',
                        help='Run a short animation demo to test your terminal')
    return parser.parse_args()

def run_demo():
    """Run a demo of all animations to test compatibility."""
    from rr.animations import (
        show_title_screen, show_gunshot, show_click, 
        show_spin, show_win, show_death,
        show_tournament_win, show_dramatic_choice,
        show_special_event, show_round_start,
        show_game_over
    )
    
    print("Running animation demo...")
    
    # Test a selection of animations
    input("Press Enter to test title screen...")
    show_title_screen()
    
    input("Press Enter to test gunshot animation...")
    show_gunshot()
    
    input("Press Enter to test click animation...")
    show_click()
    
    input("Press Enter to test spin animation...")
    show_spin()
    
    input("Press Enter to test win animation...")
    show_win("Demo Player")
    
    input("Press Enter to test death animation...")
    show_death("Demo Player")
    
    input("Press Enter to test special event animation...")
    show_special_event("DEMO EVENT")
    
    print("Demo complete!")

def main():
    """Main entry point for the Russian Roulette game."""
    args = parse_args()
    
    try:
        print("Russian Roulette Game v2.0")
        
        # Handle command line options
        if args.no_animations:
            print("Animations disabled by command line argument.")
            # Force animations off
            global ANIMATIONS_WORKING
            ANIMATIONS_WORKING = False
        elif args.demo:
            # Run the demo mode
            print("Running in demo mode to test animations...")
            test_animation()
            if ANIMATIONS_WORKING:
                run_demo()
            sys.exit(0)
        else:
            # Normal startup with animation test
            print("Testing animation capabilities...")
            test_animation()
        
        # Set up game and start main menu
        setup_game()
        main_menu()
    except KeyboardInterrupt:
        print("\n\nGame terminated by user. Goodbye!")

if __name__ == "__main__":
    main()
