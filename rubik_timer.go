// rubik_timer.go — Go версия

package main

import (
	"bufio"
	"encoding/json"
	"fmt"
	"math/rand"
	"os"
	"strings"
	"time"
)

type Solve struct {
	Time      float64 `json:"time"`
	Scramble  string  `json:"scramble"`
	Timestamp string  `json:"timestamp"`
}

type RubikTimer struct {
	Solves []Solve
	file   string
	rand   *rand.Rand
	moves  []string
}

func NewRubikTimer() *RubikTimer {
	r := &RubikTimer{
		file:  "solves.json",
		rand:  rand.New(rand.NewSource(time.Now().UnixNano())),
		moves: []string{"R", "R'", "L", "L'", "U", "U'", "D", "D'", "F", "F'", "B", "B'"},
	}
	r.load()
	return r
}

func (r *RubikTimer) load() {
	data, err := os.ReadFile(r.file)
	if err != nil {
		r.Solves = []Solve{}
		return
	}
	json.Unmarshal(data, &r.Solves)
}

func (r *RubikTimer) save() {
	data, _ := json.MarshalIndent(r.Solves, "", "  ")
	os.WriteFile(r.file, data, 0644)
}

func (r *RubikTimer) generateScramble() string {
	scramble := []string{}
	lastMove := ""
	for i := 0; i < 20; i++ {
		move := r.moves[r.rand.Intn(len(r.moves))]
		for string(move[0]) == lastMove {
			move = r.moves[r.rand.Intn(len(r.moves))]
		}
		scramble = append(scramble, move)
		lastMove = string(move[0])
	}
	return strings.Join(scramble, " ")
}

func (r *RubikTimer) getStats() (int, float64, float64, float64) {
	if len(r.Solves) == 0 {
		return 0, 0, 0, 0
	}
	best := r.Solves[0].Time
	worst := r.Solves[0].Time
	sum := 0.0
	for _, s := range r.Solves {
		if s.Time < best {
			best = s.Time
		}
		if s.Time > worst {
			worst = s.Time
		}
		sum += s.Time
	}
	return len(r.Solves), best, worst, sum / float64(len(r.Solves))
}

func (r *RubikTimer) printStats() {
	count, best, worst, avg := r.getStats()
	if count == 0 {
		fmt.Println("\x1b[33mНет сохранённых попыток.\x1b[0m")
		return
	}
	fmt.Println("\x1b[36m📊 Статистика:\x1b[0m")
	fmt.Printf("  Попыток: %d\n", count)
	fmt.Printf("  Лучшее время: %.2f сек\n", best)
	fmt.Printf("  Худшее время: %.2f сек\n", worst)
	fmt.Printf("  Среднее время: %.2f сек\n", avg)
}

func (r *RubikTimer) run() {
	reader := bufio.NewReader(os.Stdin)
	fmt.Println("\x1b[36m🧩 Rubik's Cube Timer (Go)\x1b[0m")
	fmt.Println("Нажмите Enter для старта... (или 'q' для выхода)")

	for {
		scramble := r.generateScramble()
		fmt.Printf("\x1b[33mСкрамбл: %s\x1b[0m\n", scramble)
		fmt.Println()

		fmt.Print("\x1b[32mНажмите Enter для старта...\x1b[0m")
		reader.ReadString('\n')

		fmt.Println("\x1b[31m⏱️ Сборка... (нажмите Enter для остановки)\x1b[0m")
		start := time.Now()

		reader.ReadString('\n')

		elapsed := time.Since(start).Seconds()

		fmt.Printf("\x1b[32m⏱️ Время: %.2f сек\x1b[0m\n", elapsed)

		fmt.Print("Сохранить результат? (y/n): ")
		save, _ := reader.ReadString('\n')
		save = strings.TrimSpace(strings.ToLower(save))
		if save == "y" {
			r.Solves = append(r.Solves, Solve{
				Time:      elapsed,
				Scramble:  scramble,
				Timestamp: time.Now().Format(time.RFC3339),
			})
			r.save()
			fmt.Println("\x1b[32m💾 Сохранено!\x1b[0m")
		}

		r.printStats()

		fmt.Print("\nПродолжить? (y/n): ")
		cont, _ := reader.ReadString('\n')
		cont = strings.TrimSpace(strings.ToLower(cont))
		if cont != "y" {
			break
		}
		fmt.Println()
	}
	fmt.Println("До свидания!")
}

func main() {
	timer := NewRubikTimer()
	timer.run()
}
