use console::style;
use std::time::{SystemTime, UNIX_EPOCH};

const BANNER: &str = r"
___________
\_   _____/_________________ ___.__.
 |    __/ ___ \_  __ \_  __ \   |  |
 |      \  ___/|  | \/|  | \/\___  |
 \___  / \___  \__|   |__|   / ____|
     \/      \/              \/

";

const fn rgb(r: u8, g: u8, b: u8) -> u8 {
    16 + 36 * r + 6 * g + b
}

const GRADIENTS: [[u8; 7]; 4] = [
    // yellow → dark red
    [
        rgb(5, 4, 0),
        rgb(5, 3, 0),
        rgb(5, 2, 0),
        rgb(5, 1, 0),
        rgb(5, 0, 0),
        rgb(4, 0, 0),
        rgb(3, 0, 0),
    ],
    // light green → dark green
    [
        rgb(3, 5, 0),
        rgb(2, 5, 0),
        rgb(1, 5, 0),
        rgb(0, 5, 0),
        rgb(0, 4, 0),
        rgb(0, 3, 0),
        rgb(0, 2, 0),
    ],
    // pink → purple
    [
        rgb(5, 0, 5),
        rgb(4, 0, 5),
        rgb(3, 0, 5),
        rgb(2, 0, 5),
        rgb(1, 0, 5),
        rgb(1, 0, 4),
        rgb(1, 0, 3),
    ],
    // pink → cyan
    [
        rgb(5, 0, 5),
        rgb(4, 1, 5),
        rgb(3, 2, 5),
        rgb(2, 3, 5),
        rgb(1, 4, 5),
        rgb(0, 5, 5),
        rgb(0, 4, 5),
    ],
];

pub fn display_banner() {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.subsec_nanos());

    let colors = GRADIENTS[nanos as usize % GRADIENTS.len()];

    for (index, line) in BANNER.lines().enumerate() {
        let color = colors[index % colors.len()];
        println!("{}", style(line).color256(color).bold());
    }
}
