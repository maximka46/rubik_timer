<?php
// rubik_timer.php — PHP версия

class RubikTimer {
    private $solves = [];
    private $dataFile = 'solves.json';
    private $moves = ['R', "R'", 'L', "L'", 'U', "U'", 'D', "D'", 'F', "F'", 'B', "B'"];

    public function __construct() {
        $this->loadHistory();
    }

    private function loadHistory() {
        if (file_exists($this->dataFile)) {
            $data = file_get_contents($this->dataFile);
            $this->solves = json_decode($data, true) ?: [];
        }
    }

    private function saveHistory() {
        file_put_contents($this->dataFile, json_encode($this->solves, JSON_PRETTY_PRINT));
    }

    private function generateScramble() {
        $scramble = [];
        $lastMove = '';
        for ($i = 0; $i < 20; $i++) {
            $move = $this->moves[array_rand($this->moves)];
            while ($move[0] == $lastMove) {
                $move = $this->moves[array_rand($this->moves)];
            }
            $scramble[] = $move;
            $lastMove = $move[0];
        }
        return implode(' ', $scramble);
    }

    private function getStats() {
        if (empty($this->solves)) return null;
        $times = array_column($this->solves, 'time');
        return [
            'count' => count($times),
            'best' => min($times),
            'worst' => max($times),
            'average' => array_sum($times) / count($times),
            'total' => array_sum($times)
        ];
    }

    private function printStats() {
        $stats = $this->getStats();
        if (!$stats) {
            echo "\033[33mНет сохранённых попыток.\033[0m\n";
            return;
        }
        echo "\033[36m📊 Статистика:\033[0m\n";
        echo "  Попыток: {$stats['count']}\n";
        echo "  Лучшее время: " . round($stats['best'], 2) . " сек\n";
        echo "  Худшее время: " . round($stats['worst'], 2) . " сек\n";
        echo "  Среднее время: " . round($stats['average'], 2) . " сек\n";
        echo "  Общее время: " . round($stats['total'], 2) . " сек\n";
    }

    public function run() {
        echo "\033[36m🧩 Rubik's Cube Timer (PHP)\033[0m\n";
        echo "Нажмите Enter для старта... (или 'q' для выхода)\n\n";

        while (true) {
            $scramble = $this->generateScramble();
            echo "\033[33mСкрамбл: $scramble\033[0m\n\n";

            echo "\033[32mНажмите Enter для старта...\033[0m";
            fgets(STDIN);

            echo "\033[31m⏱️ Сборка... (нажмите Enter для остановки)\033[0m\n";
            $start = microtime(true);

            fgets(STDIN);

            $elapsed = microtime(true) - $start;
            echo "\033[32m⏱️ Время: " . round($elapsed, 2) . " сек\033[0m\n";

            echo "Сохранить результат? (y/n): ";
            $save = strtolower(trim(fgets(STDIN)));
            if ($save == 'y') {
                $this->solves[] = [
                    'time' => $elapsed,
                    'scramble' => $scramble,
                    'timestamp' => date('c')
                ];
                $this->saveHistory();
                echo "\033[32m💾 Сохранено!\033[0m\n";
            }

            $this->printStats();

            echo "\nПродолжить? (y/n): ";
            $cont = strtolower(trim(fgets(STDIN)));
            if ($cont != 'y') break;
            echo "\n";
        }
        echo "До свидания!\n";
    }
}

$timer = new RubikTimer();
$timer->run();
?>
