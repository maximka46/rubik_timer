// rubik_timer.rs — Rust версия

use rand::seq::SliceRandom;
use rand::thread_rng;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{self, Write};
use std::time::Instant;

#[derive(Serialize, Deserialize, Clone)]
struct Solve {
    time: f64,
    scramble: String,
    timestamp: String,
}

struct RubikTimer {
    solves: Vec<Solve>,
    file: String,
    moves: Vec<String>,
}

impl RubikTimer {
    fn new() -> Self {
        let mut timer = RubikTimer {
            solves: Vec::new(),
            file: "solves.json".to_string(),
            moves: vec!["R".to_string(), "R'".to_string(), "L".to_string(), "L'".to_string(),
                        "U".to_string(), "U'".to_string(), "D".to_string(), "D'".to_string(),
                        "F".to_string(), "F'".to_string(), "B".to_string(), "B'".to_string()],
        };
        timer.load();
        timer
    }

    fn load(&mut self) {
        if let Ok(data) = fs::read_to_string(&self.file) {
            if let Ok(solves) = serde_json::from_str(&data) {
                self.solves = solves;
                return;
            }
        }
        self.solves = Vec::new();
    }

    fn save(&self) {
        let data = serde_json::to_string_pretty(&self.solves).unwrap();
        fs::write(&self.file, data).unwrap();
    }

    fn generate_scramble(&mut self) -> String {
        let mut rng = thread_rng();
        let mut scramble = Vec::new();
        let mut last_move = "";
        for _ in 0..20 {
            let mut move_str = self.moves.choose(&mut rng).unwrap().clone();
            while move_str.starts_with(last_move) {
                move_str = self.moves.choose(&mut rng).unwrap().clone();
            }
            scramble.push(move_str.clone());
            last_move = &move_str[0..1];
        }
        scramble.join(" ")
    }

    fn print_stats(&self) {
        if self.solves.is_empty() {
            println!("\x1b[33mНет сохранённых попыток.\x1b[0m");
            return;
        }
        let times: Vec<f64> = self.solves.iter().map(|s| s.time).collect();
        let best = times.iter().fold(f64::INFINITY, |a, &b| a.min(b));
        let worst = times.iter().fold(0.0, |a, &b| a.max(b));
        let sum: f64 = times.iter().sum();
        let avg = sum / times.len() as f64;
        println!("\x1b[36m📊 Статистика:\x1b[0m");
        println!("  Попыток: {}", times.len());
        println!("  Лучшее время: {:.2} сек", best);
        println!("  Худшее время: {:.2} сек", worst);
        println!("  Среднее время: {:.2} сек", avg);
        println!("  Общее время: {:.2} сек", sum);
    }

    fn run(&mut self) {
        println!("\x1b[36m🧩 Rubik's Cube Timer (Rust)\x1b[0m");
        println!("Нажмите Enter для старта... (или 'q' для выхода)\n");

        loop {
            let scramble = self.generate_scramble();
            println!("\x1b[33mСкрамбл: {}\x1b[0m\n", scramble);

            print!("\x1b[32mНажмите Enter для старта...\x1b[0m");
            io::stdout().flush().unwrap();
            let mut input = String::new();
            io::stdin().read_line(&mut input).unwrap();

            println!("\x1b[31m⏱️ Сборка... (нажмите Enter для остановки)\x1b[0m");
            let start = Instant::now();

            io::stdin().read_line(&mut input).unwrap();

            let elapsed = start.elapsed().as_secs_f64();
            println!("\x1b[32m⏱️ Время: {:.2} сек\x1b[0m", elapsed);

            print!("Сохранить результат? (y/n): ");
            io::stdout().flush().unwrap();
            let mut save = String::new();
            io::stdin().read_line(&mut save).unwrap();
            if save.trim().to_lowercase() == "y" {
                self.solves.push(Solve {
                    time: elapsed,
                    scramble: scramble.clone(),
                    timestamp: chrono::Utc::now().to_rfc3339(),
                });
                self.save();
                println!("\x1b[32m💾 Сохранено!\x1b[0m");
            }

            self.print_stats();

            print!("\nПродолжить? (y/n): ");
            io::stdout().flush().unwrap();
            let mut cont = String::new();
            io::stdin().read_line(&mut cont).unwrap();
            if cont.trim().to_lowercase() != "y" {
                break;
            }
            println!();
        }
        println!("До свидания!");
    }
}

fn main() {
    let mut timer = RubikTimer::new();
    timer.run();
}
