// rubik_timer.cs — C# версия

using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Text.Json;

class Solve {
    public double Time { get; set; }
    public string Scramble { get; set; }
    public string Timestamp { get; set; }
}

class RubikTimer {
    private List<Solve> solves = new List<Solve>();
    private const string DataFile = "solves.json";
    private Random rand = new Random();
    private string[] moves = {"R", "R'", "L", "L'", "U", "U'", "D", "D'", "F", "F'", "B", "B'"};

    public RubikTimer() {
        LoadHistory();
    }

    private void LoadHistory() {
        if (File.Exists(DataFile)) {
            try {
                string json = File.ReadAllText(DataFile);
                solves = JsonSerializer.Deserialize<List<Solve>>(json) ?? new List<Solve>();
            } catch {
                solves = new List<Solve>();
            }
        }
    }

    private void SaveHistory() {
        string json = JsonSerializer.Serialize(solves, new JsonSerializerOptions { WriteIndented = true });
        File.WriteAllText(DataFile, json);
    }

    private string GenerateScramble() {
        string[] scramble = new string[20];
        string lastMove = "";
        for (int i = 0; i < 20; i++) {
            string move = moves[rand.Next(moves.Length)];
            while (move[0].ToString() == lastMove) {
                move = moves[rand.Next(moves.Length)];
            }
            scramble[i] = move;
            lastMove = move[0].ToString();
        }
        return string.Join(" ", scramble);
    }

    private void PrintStats() {
        if (solves.Count == 0) {
            Console.WriteLine("\u001B[33mНет сохранённых попыток.\u001B[0m");
            return;
        }
        var times = solves.Select(s => s.Time).ToList();
        Console.WriteLine("\u001B[36m📊 Статистика:\u001B[0m");
        Console.WriteLine($"  Попыток: {times.Count}");
        Console.WriteLine($"  Лучшее время: {times.Min():F2} сек");
        Console.WriteLine($"  Худшее время: {times.Max():F2} сек");
        Console.WriteLine($"  Среднее время: {times.Average():F2} сек");
        Console.WriteLine($"  Общее время: {times.Sum():F2} сек");
    }

    public void Run() {
        Console.WriteLine("\u001B[36m🧩 Rubik's Cube Timer (C#)\u001B[0m");
        Console.WriteLine("Нажмите Enter для старта... (или 'q' для выхода)\n");

        while (true) {
            string scramble = GenerateScramble();
            Console.WriteLine($"\u001B[33mСкрамбл: {scramble}\u001B[0m\n");

            Console.Write("\u001B[32mНажмите Enter для старта...\u001B[0m");
            Console.ReadLine();

            Console.WriteLine("\u001B[31m⏱️ Сборка... (нажмите Enter для остановки)\u001B[0m");
            var start = DateTime.Now;

            Console.ReadLine();

            var elapsed = (DateTime.Now - start).TotalSeconds;
            Console.WriteLine($"\u001B[32m⏱️ Время: {elapsed:F2} сек\u001B[0m");

            Console.Write("Сохранить результат? (y/n): ");
            string save = Console.ReadLine().ToLower();
            if (save == "y") {
                solves.Add(new Solve {
                    Time = elapsed,
                    Scramble = scramble,
                    Timestamp = DateTime.Now.ToString("o")
                });
                SaveHistory();
                Console.WriteLine("\u001B[32m💾 Сохранено!\u001B[0m");
            }

            PrintStats();

            Console.Write("\nПродолжить? (y/n): ");
            string cont = Console.ReadLine().ToLower();
            if (cont != "y") break;
            Console.WriteLine();
        }
        Console.WriteLine("До свидания!");
    }

    public static void Main() {
        new RubikTimer().Run();
    }
}
