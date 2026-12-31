use colored::{self, Colorize};

pub fn print_weather(code: u8, day: u8) {
    if (code == 0 || code == 1 || code == 2) && day == 1 {
        match code {
            0 => {
                println!("\r|-------------------------|");
                println!("|     {}       {}      {}    |", "\\".yellow(), "|".yellow(), "/".yellow());
                println!("|      {}      {}     {}     |", "\\".yellow(), "|".yellow(), "/".yellow());
                println!("|       {}      |", "------------".yellow());
                println!("|      {}            {}     |", "/".yellow(), "\\".yellow());
                println!("|  {}              {} |", "___|".yellow(), "|___".yellow());
                println!("|     {}              {}    |", "|".yellow(), "|".yellow());
                println!("|      {}     |", "\\____________/".yellow());
                println!("|      {}      {}     {}     |", "/".yellow(), "|".yellow(), "\\".yellow());
                println!("|     {}       {}      {}    |", "/".yellow(), "|".yellow(), "\\".yellow());
                println!("|-------------------------|");
                println!("Sunny");
            }
            1 | 2 => {
                println!("\r|-------------------------|");
                println!("|     {}       {}      {}    |", "\\".yellow(), "|".yellow(), "/".yellow());
                println!("|      {}      {}     {}     |", "\\".yellow(), "|".yellow(), "/".yellow());
                println!("|       {}      |", "------------".yellow());
                println!("|      {}            {}     |", "/".yellow(), "\\".yellow());
                println!("|  {}           _/-\\_{} |", "___|".yellow(), "__".yellow());
                println!("|     {}_         /_____\\  |", "|".yellow());
                println!("|    _/ \\_{}     |", "__________/".yellow());
                println!("|   /     \\   {}     {}     |", "|".yellow(), "\\".yellow());
                println!("|  /______/   {}      {}    |", "|".yellow(), "\\".yellow());
                println!("|-------------------------|");
                println!("Partly cloudy");
            }
            _ => {}
        }
    } else {
        match code {
            0 => {
                println!("\r|-------------------------|");
                println!("|      _______     *      |");
                println!("|  *  /    _  \\  *        |");
                println!("|    /  o / \\__\\          |");
                println!("|   |    |            *   |");
                println!("|   |  o |                |");
                println!("|   |    |                |");
                println!("|   \\o   \\ * __           |");
                println!("|    \\  O \\_/ /           |");
                println!("|  *  \\______/     *      |");
                println!("|-------------------------|");
                println!("Starry")
            }
            1 | 2 => {
                println!("\r|-------------------------|");
                println!("|      _______     *      |");
                println!("|  *  /    _  \\  *  __    |");
                println!("|    /  o / \\__\\   /  \\   |");
                println!("|   |    |        |    \\  |");
                println!("|   |  o |        \\_____) |");
                println!("|   |    |                |");
                println!("|   -------               |");
                println!("|  /       \\__      *     |");
                println!("|  (___________\\          |");
                println!("|-------------------------|");
                println!("Cloudy")
            }
            3 => {
                println!("\r|-------------------------|");
                println!("|              _____      |");
                println!("|       ______/     \\     |");
                println!("|      /             |    |");
                println!("|     /              \\    |");
                println!("|    /                \\   |");
                println!("|   |__________________|  |");
                println!("|                         |");
                println!("|                         |");
                println!("|                         |");
                println!("|-------------------------|");
                println!("Overcast");
            }
            45 | 48 => {
                println!("\r|-------------------------|");
                println!("|                         |");
                println!("|                         |");
                println!("|  _   _   _   _   _   _  |");
                println!("|_/ \\_/ \\_/ \\_/ \\_/ \\_/ \\_|");
                println!("|  _   _   _   _   _   _  |");
                println!("|_/ \\_/ \\_/ \\_/ \\_/ \\_/ \\_|");
                println!("|  _   _   _   _   _   _  |");
                println!("|_/ \\_/ \\_/ \\_/ \\_/ \\_/ \\_|");
                println!("|                         |");
                println!("|-------------------------|");
                println!("Foggy");
            }
            51 | 53 | 55 => {
                println!("\r|-------------------------|");
                println!("|              _____      |");
                println!("|       ______/     \\     |");
                println!("|      /             |    |");
                println!("|     /              \\    |");
                println!("|    /                \\   |");
                println!("|   |__________________|  |");
                println!("|                         |");
                println!("|     {}            {}      |", "/".blue(), "/".blue());
                println!("|                         |");
                println!("|-------------------------|");
                println!("Light rain");
            }
            61 | 63 | 65 | 80 | 81 | 82 => {
                println!("\r|-------------------------|");
                println!("|              _____      |");
                println!("|       ______/     \\     |");
                println!("|      /             |    |");
                println!("|     /              \\    |");
                println!("|    /                \\   |");
                println!("|   |__________________|  |");
                println!("|                         |");
                println!("|     {}       |", "/   /   /   /".blue());
                println!("|       {}         |", "/   /   /".blue());
                println!("|-------------------------|");
                println!("Heavy rain");
            }
            66 | 67 => {
                println!("\r|-------------------------|");
                println!("|              _____      |");
                println!("|       ______/     \\     |");
                println!("|      /             |    |");
                println!("|     /              \\    |");
                println!("|    /                \\   |");
                println!("|   |__________________|  |");
                println!("|                         |");
                println!("|      {}      |", "/     /     /".blue());
                println!("|     *     *     *       |");
                println!("|-------------------------|");
                println!("Freezing rain");
            }
            71 | 73 | 77 => {
                println!("\r|-------------------------|");
                println!("|              _____      |");
                println!("|       ______/     \\     |");
                println!("|      /             |    |");
                println!("|     /              \\    |");
                println!("|    /                \\   |");
                println!("|   |__________________|  |");
                println!("|                         |");
                println!("|      *          *       |");
                println!("|                         |");
                println!("|-------------------------|");
                println!("Light snow");
            }
            75 | 85 | 86 => {
                println!("\r|-------------------------|");
                println!("|              _____      |");
                println!("|       ______/     \\     |");
                println!("|      /             |    |");
                println!("|     /              \\    |");
                println!("|    /                \\   |");
                println!("|   |__________________|  |");
                println!("|                         |");
                println!("|      *     *     *      |");
                println!("|   *     *     *         |");
                println!("|-------------------------|");
                println!("Heavy snow");
            }
            95 => {
                println!("\r|-------------------------|");
                println!("|              _____      |");
                println!("|       ______/     \\     |");
                println!("|      /             |    |");
                println!("|     /              \\    |");
                println!("|    /                \\   |");
                println!("|   |__________________|  |");
                println!("|            {}            |", "/".yellow());
                println!("|     {}  {}  {}    |", "/  /".blue(), "/___".yellow(), "/  /".blue());
                println!("|      {}    {}   {}   |", "/  /".blue(), "/".yellow(), "/  /".blue());
                println!("|-------------------------|");
                println!("Stormy");
            }
            96 | 99 => {
                println!("\r|-------------------------|");
                println!("|              _____      |");
                println!("|       ______/     \\     |");
                println!("|      /             |    |");
                println!("|     /              \\    |");
                println!("|    /                \\   |");
                println!("|   |__________________|  |");
                println!("|            {}            |", "/".yellow());
                println!("|     o  o  {}     o    |", "/___".yellow());
                println!("|      o       {}   o      |", "/".yellow());
                println!("|-------------------------|");
                println!("Hail");
            }
            _ => {
                println!("\r|-------------------------|");
                println!("|                         |");
                println!("|                         |");
                println!("|                         |");
                println!("|           ????          |");
                println!("|           ????          |");
                println!("|           ????          |");
                println!("|                         |");
                println!("|                         |");
                println!("|                         |");
                println!("|-------------------------|");
                println!("Unknown");
            }
        }
    }
}
