use rand::seq::{IteratorRandom};
use std::collections::HashSet;
use std::io;
use std::process::exit;

// Структура, которая содержит стейты нашей игры
struct GameState {
    attempts: u8,
}

fn main(){
    let words = load_words(); // Загружаем все слова

    println!("Привет! Это игра Виселница, попробуй отгадать слово. \
    Для начала выбери вариант:\n1 - начать играть\n2 - выйти");

    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Ошибка чтения"); // Читаем, ввод

    // Обрабатываем варианты юзера
    match input.as_str().trim() {
        "1" => start_game(words),
        "2" => leave(),
        _   => println!("Неизвестный ввод, выбери число 1 либо 2"),
    };
}

fn start_game(words: HashSet<String>) {
    // Инциализируем базовый стейт кол-во попыток
    let mut state = GameState {
        attempts: 0
    };

    println!("Игра началась!");

    let word = random_from_set(&words).unwrap().to_string(); // Получаем рандомное слово
    let mut pattern_word = draw_pattern_word(&word); // Рисуем его паттерн

    println!("Загадано: {}", pattern_word);

    loop {
        // Обрабатываем нажатие на клавиатуре юзера
        match keyboard_handler() {
            // Если символ введёт верно, то рисуем на паттерне нашу букву
            Ok(ch) => draw_chars(ch, &mut pattern_word, &word, &mut state.attempts),
            Err(e) => println!("Ошибка: {}", e),
        }

        println!("Слово: {}", pattern_word);

        // Проверяем, если в слове не остались "_", значит юзер победил
        if !pattern_word.contains('_') {
            println!("Вы выиграли! Слово было: {}", word);
            break;
        }

        // Если попыток больше или равно 6, то проиграл
        if state.attempts >= 6 {
            println!("Вы проиграли! Слово было: {}", word);
            break;
        }
    }
}

fn leave() {
    println!("Вы вышли из игры");
    exit(0); // Просто завершаем наш процесс
}

fn random_from_set<T: Clone>(set: &HashSet<T>) -> Option<T> {
    set.iter().choose(&mut rand::rng()).cloned() // Рандомим и возвращаем слово
}

fn load_words() -> HashSet<String> {
    [
        "стакан", "тетрадь", "компас", "машина",
        "часы", "море", "город", "солнце",
        "ветер", "облако", "дерево", "птица",
        "рыба", "собака",
    ]
        .iter()
        .map(|&s| s.to_string())
        .collect()
}

fn draw_pattern_word(word: &str) -> String {
    "_".repeat(word.chars().count()) // если слово из 5 символов, то будут 5 чёрточек
}

fn draw_chars(ch: char, mystery: &mut String, word: &str, attempts: &mut u8) {
    let max_attempts = 6; // Макс. кол-во попыток
    let mut found = false; // Нашёл ли букву

    // Перебираем наше слово
    for (index, c) in word.chars().enumerate() {
        // Если в слове похожая буква найдена, то меняем в паттерне _ на букву
        if ch == c {
            // Получаем наш паттерн
            let mut pattern: Vec<_> = mystery.chars().collect();
            // по индексу подставляем букву вместо _
            pattern[index] = c;
            *mystery = pattern.into_iter().collect();
            // Говорим, что чувак нашёл букву
            found = true;
        }
    }

    // Если не нашёл
    if !found {
        *attempts += 1;
        println!("Неверно! Ошибок: {}/{}", *attempts, max_attempts);
    }
}

fn keyboard_handler() -> io::Result<char> {
    let mut input_char = String::new();

    io::stdin().read_line(&mut input_char)?; // Читаем, что ввёл юзер

    let input_char = input_char.trim(); // Убираем всякие пробелы, если случайно поставил

    let ch = input_char
        .chars()
        .next()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "Пустой ввод"))?;// Получаем символы и обрабатываем, что там не пусто

    if input_char.chars().count() > 1 { // Проверяем, что символ только 1 т.е. наша буква
       return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Нужно ввести ровно одну букву",
        ));
    }

    Ok(ch)
}
