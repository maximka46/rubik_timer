

### 1. `rubik_timer.py` (Python)

```python
# rubik_timer.py — Python версия

import random
import json
import time
import os
from datetime import datetime
from colorama import init, Fore, Style

init(autoreset=True)
DATA_FILE = "solves.json"

class RubikTimer:
    def __init__(self):
        self.solves = []
        self.load_history()
        self.moves = ["R", "R'", "L", "L'", "U", "U'", "D", "D'", "F", "F'", "B", "B'"]
        self.scramble_length = 20

    def load_history(self):
        if os.path.exists(DATA_FILE):
            try:
                with open(DATA_FILE, 'r', encoding='utf-8') as f:
                    self.solves = json.load(f)
            except:
                self.solves = []

    def save_history(self):
        with open(DATA_FILE, 'w', encoding='utf-8') as f:
            json.dump(self.solves, f, indent=2)

    def generate_scramble(self):
        """Генерирует случайный скрамбл."""
        scramble = []
        last_move = ""
        for _ in range(self.scramble_length):
            move = random.choice(self.moves)
            # Избегаем повторяющихся ходов
            while move[0] == last_move:
                move = random.choice(self.moves)
            scramble.append(move)
            last_move = move[0]
        return " ".join(scramble)

    def get_stats(self):
        if not self.solves:
            return None
        times = [s['time'] for s in self.solves]
        return {
            'count': len(times),
            'best': min(times),
            'worst': max(times),
            'average': sum(times) / len(times),
            'total': sum(times),
        }

    def print_stats(self):
        stats = self.get_stats()
        if not stats:
            print(Fore.YELLOW + "Нет сохранённых попыток.")
            return
        print(Fore.CYAN + "📊 Статистика:")
        print(f"  Попыток: {stats['count']}")
        print(f"  Лучшее время: {stats['best']:.2f} сек")
        print(f"  Худшее время: {stats['worst']:.2f} сек")
        print(f"  Среднее время: {stats['average']:.2f} сек")
        print(f"  Общее время: {stats['total']:.2f} сек")

    def run(self):
        print(Fore.CYAN + "🧩 Rubik's Cube Timer (Python)")
        print("Нажмите пробел для старта... (или 'q' для выхода)")
        print()

        while True:
            scramble = self.generate_scramble()
            print(Fore.YELLOW + f"Скрамбл: {scramble}")
            print()

            input(Fore.GREEN + "Нажмите Enter для старта...")

            print(Fore.RED + "⏱️ Сборка... (нажмите Enter для остановки)")
            start = time.time()

            input()

            end = time.time()
            elapsed = end - start

            print(Fore.GREEN + f"⏱️ Время: {elapsed:.2f} сек")

            # Сохранение
            save = input("Сохранить результат? (y/n): ").lower()
            if save == 'y':
                self.solves.append({
                    'time': elapsed,
                    'scramble': scramble,
                    'timestamp': datetime.now().isoformat()
                })
                self.save_history()
                print(Fore.GREEN + "💾 Сохранено!")

            self.print_stats()

            cont = input("\nПродолжить? (y/n): ").lower()
            if cont != 'y':
                break
            print()

        print("До свидания!")

def main():
    timer = RubikTimer()
    timer.run()

if __name__ == "__main__":
    main()
