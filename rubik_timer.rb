# rubik_timer.rb — Ruby версия

require 'json'
require 'time'

DATA_FILE = 'solves.json'

class RubikTimer
  def initialize
    @solves = []
    @moves = ['R', "R'", 'L', "L'", 'U', "U'", 'D', "D'", 'F', "F'", 'B', "B'"]
    load_history
  end

  def load_history
    if File.exist?(DATA_FILE)
      begin
        @solves = JSON.parse(File.read(DATA_FILE))
      rescue
        @solves = []
      end
    end
  end

  def save_history
    File.write(DATA_FILE, JSON.pretty_generate(@solves))
  end

  def generate_scramble
    scramble = []
    last_move = ''
    20.times do
      move = @moves.sample
      while move[0] == last_move
        move = @moves.sample
      end
      scramble << move
      last_move = move[0]
    end
    scramble.join(' ')
  end

  def stats
    return nil if @solves.empty?
    times = @solves.map { |s| s['time'] }
    {
      count: times.size,
      best: times.min,
      worst: times.max,
      average: times.sum / times.size.to_f,
      total: times.sum
    }
  end

  def print_stats
    s = stats
    if s.nil?
      puts "\e[33mНет сохранённых попыток.\e[0m"
      return
    end
    puts "\e[36m📊 Статистика:\e[0m"
    puts "  Попыток: #{s[:count]}"
    puts "  Лучшее время: #{s[:best].round(2)} сек"
    puts "  Худшее время: #{s[:worst].round(2)} сек"
    puts "  Среднее время: #{s[:average].round(2)} сек"
    puts "  Общее время: #{s[:total].round(2)} сек"
  end

  def run
    puts "\e[36m🧩 Rubik's Cube Timer (Ruby)\e[0m"
    puts "Нажмите Enter для старта... (или 'q' для выхода)\n"

    loop do
      scramble = generate_scramble
      puts "\e[33mСкрамбл: #{scramble}\e[0m\n"

      print "\e[32mНажмите Enter для старта...\e[0m"
      gets

      puts "\e[31m⏱️ Сборка... (нажмите Enter для остановки)\e[0m"
      start = Time.now

      gets

      elapsed = Time.now - start
      puts "\e[32m⏱️ Время: #{elapsed.round(2)} сек\e[0m"

      print "Сохранить результат? (y/n): "
      save = gets.chomp.downcase
      if save == 'y'
        @solves << {
          'time' => elapsed,
          'scramble' => scramble,
          'timestamp' => Time.now.iso8601
        }
        save_history
        puts "\e[32m💾 Сохранено!\e[0m"
      end

      print_stats

      print "\nПродолжить? (y/n): "
      cont = gets.chomp.downcase
      break unless cont == 'y'
      puts
    end
    puts "До свидания!"
  end
end

timer = RubikTimer.new
timer.run
