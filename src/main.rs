use rand::Rng;
use std::fs::File;
use std::io;
use std::io::Write;

fn main() {
    let mainloop = 'outer: loop {
        println!("Podaj liczbę");

        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");

        let x: u64 = match input.trim().parse::<u64>() {
            Ok(v) => v,
            Err(_) => {
                break true;
            }
        };

        if x == 0 {
            break false;
        }

        let x = x + rand::thread_rng().gen_range(0..=5);

        println!("{}", x);

        let powers_arr = make_powers_array(x);
        let collatz_arr = collatz_checker_array(powers_arr);
        save_bool_array_to_file(collatz_arr).expect("Błąd przy zapisie do pliku");

        'inner: loop {
            let (message, count) = read_tuple();
            if message.trim().is_empty() {
                break 'outer false;
            }
            if count < 0 {
                println!("Wprowadzono niepoprawną liczbę powtórzeń");
                break 'inner;
            }
            for i in 0..count {
                println!("{}. {}", i, message);
            }
        }
    };

    match mainloop {
        true => println!("true - pętla zakończona z powodu błędu"),
        false => println!("false - pętla zakończona z woli użytkownika"),
    }
}

fn read_tuple() -> (String, i16) {
    let mut message = String::new();
    let mut input = String::new();
    println!("Podaj wiadomość (pusta wiadomość kończy program)");
    io::stdin()
        .read_line(&mut message)
        .expect("Failed to read line");
    message = message.trim().to_string();
    if message.is_empty() {
        return (message, i16::default());
    }
    println!("Podaj liczbę powtórzeń wiadomości");
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    let n: i16 = input.trim().parse::<i16>().unwrap_or(-1);

    (message, n)
}

fn save_bool_array_to_file(arr: [bool; 10]) -> std::io::Result<()> {
    let mut text = String::new();

    for item in arr {
        text.push_str(&format!("{}, ", item));
    }

    let mut file = File::create("result.txt").expect("Błąd podczas tworzenia pliku");
    file.write_all(text.as_bytes())
        .expect("Błąd podczas zapisu do pliku");

    Ok(())
}

fn make_powers_array(value: u64) -> [u64; 10] {
    let mut ret: [u64; 10] = [0; 10];
    let mut v = value;

    for item in &mut ret {
        *item = v;
        v *= value;
    }

    ret
}

fn collatz_checker_array(array: [u64; 10]) -> [bool; 10] {
    let mut ret: [bool; 10] = [false; 10];

    for i in 0..10 {
        let mut val = array[i];
        for _j in 0..100 {
            if val == 1 {
                ret[i] = true;
                break;
            }

            if val % 2 == 0 {
                val /= 2;
            } else {
                val = 3 * val + 1;
            }
        }
    }

    ret
}
