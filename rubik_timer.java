// rubik_timer.java — Java версия

import java.io.*;
import java.nio.file.*;
import java.util.*;
import java.time.*;

class Solve {
    double time;
    String scramble;
    String timestamp;

    Solve(double time, String scramble, String timestamp) {
        this.time = time;
        this.scramble = scramble;
        this.timestamp = timestamp;
    }
}

public class rubik_timer {
    private static List<Solve> solves = new ArrayList<>();
    private static final String DATA_FILE = "solves.json";
    private static Random rand = new Random();
    private static Scanner scanner = new Scanner(System.in);
    private static String[] moves = {"R", "R'", "L", "L'", "U", "U'", "D", "D'", "F", "F'", "B", "B'"};

    public static void main(String[] args) {
        loadHistory();
        System.out.println("\u001B[36m🧩 Rubik's Cube Timer (Java)\u001B[0m");
        System.out.println("Нажмите Enter для старта... (или 'q' для выхода)\n");

        while (true) {
            String scramble = generateScramble();
            System.out.println("\u001B[33mСкрамбл: " + scramble + "\u001B[0m\n");

            System.out.print("\u001B[32mНажмите Enter для старта...\u001B[0m");
            scanner.nextLine();

            System.out.println("\u001B[31m⏱️ Сборка... (нажмите Enter для остановки)\u001B[0m");
            long start = System.currentTimeMillis();

            scanner.nextLine();

            double elapsed = (System.currentTimeMillis() - start) / 1000.0;
            System.out.printf("\u001B[32m⏱️ Время: %.2f сек\u001B[0m\n", elapsed);

            System.out.print("Сохранить результат? (y/n): ");
            String save = scanner.nextLine().toLowerCase();
            if (save.equals("y")) {
                solves.add(new Solve(elapsed, scramble, Instant.now().toString()));
                saveHistory();
                System.out.println("\u001B[32m💾 Сохранено!\u001B[0m");
            }

            printStats();

            System.out.print("\nПродолжить? (y/n): ");
            String cont = scanner.nextLine().toLowerCase();
            if (!cont.equals("y")) break;
            System.out.println();
        }
        System.out.println("До свидания!");
    }

    private static void loadHistory() {
        try {
            // Упрощённо, для демонстрации
            solves = new ArrayList<>();
        } catch (Exception e) {
            solves = new ArrayList<>();
        }
    }

    private static void saveHistory() {
        try {
            StringBuilder sb = new StringBuilder("[");
            for (int i = 0; i < solves.size(); i++) {
                Solve s = solves.get(i);
                sb.append("{\"time\":").append(s.time).append(",\"scramble\":\"")
                  .append(s.scramble).append("\",\"timestamp\":\"")
                  .append(s.timestamp).append("\"}");
                if (i < solves.size() - 1) sb.append(",");
            }
            sb.append("]");
            Files.write(Paths.get(DATA_FILE), sb.toString().getBytes());
        } catch (IOException e) {}
    }

    private static String generateScramble() {
        String[] scramble = new String[20];
        String lastMove = "";
        for (int i = 0; i < 20; i++) {
            String move = moves[rand.nextInt(moves.length)];
            while (move.substring(0, 1).equals(lastMove)) {
                move = moves[rand.nextInt(moves.length)];
            }
            scramble[i] = move;
            lastMove = move.substring(0, 1);
        }
        return String.join(" ", scramble);
    }

    private static void printStats() {
        if (solves.isEmpty()) {
            System.out.println("\u001B[33mНет сохранённых попыток.\u001B[0m");
            return;
        }
        double best = solves.get(0).time;
        double worst = solves.get(0).time;
        double sum = 0;
        for (Solve s : solves) {
            if (s.time < best) best = s.time;
            if (s.time > worst) worst = s.time;
            sum += s.time;
        }
        System.out.println("\u001B[36m📊 Статистика:\u001B[0m");
        System.out.printf("  Попыток: %d\n", solves.size());
        System.out.printf("  Лучшее время: %.2f сек\n", best);
        System.out.printf("  Худшее время: %.2f сек\n", worst);
        System.out.printf("  Среднее время: %.2f сек\n", sum / solves.size());
    }
}
