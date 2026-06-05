use std::io;
const ARR: [&str; 102] = [
    "On the first day of Christmas,",
    "my true love sent to me",
    "A partridge in a pear tree.",
    "On the second day of Christmas,",
    "my true love sent to me",
    "Two turtle doves,",
    "And a partridge in a pear tree.",
    "On the third day of Christmas,",
    "my true love sent to me",
    "Three French hens,",
    "Two turtle doves,",
    "And a partridge in a pear tree.",
    "On the fourth day of Christmas,",
    "my true love sent to me",
    "Four calling birds,",
    "Three French hens,",
    "Two turtle doves,",
    "And a partridge in a pear tree.",
    "On the fifth day of Christmas,",
    "my true love sent to me",
    "Five gold rings,",
    "Four calling birds,",
    "Three French hens,",
    "Two turtle doves,",
    "And a partridge in a pear tree.",
    "On the sixth day of Christmas,",
    "my true love sent to me",
    "Six geese a-laying,",
    "Five gold rings,",
    "Four calling birds,",
    "Three French hens,",
    "Two turtle doves,",
    "And a partridge in a pear tree.",
    "On the seventh day of Christmas,",
    "my true love sent to me",
    "Seven swans a-swimming,",
    "Six geese a-laying,",
    "Five gold rings,",
    "Four calling birds,",
    "Three French hens,",
    "Two turtle doves,",
    "And a partridge in a pear tree.",
    "On the eighth day of Christmas,",
    "my true love sent to me",
    "Eight maids a-milking,",
    "Seven swans a-swimming,",
    "Six geese a-laying,",
    "Five gold rings,",
    "Four calling birds,",
    "Three French hens,",
    "Two turtle doves,",
    "And a partridge in a pear tree.",
    "On the ninth day of Christmas,",
    "my true love sent to me",
    "Nine ladies dancing,",
    "Eight maids a-milking,",
    "Seven swans a-swimming,",
    "Six geese a-laying,",
    "Five gold rings,",
    "Four calling birds,",
    "Three French hens,",
    "Two turtle doves,",
    "And a partridge in a pear tree.",
    "On the tenth day of Christmas,",
    "my true love sent to me",
    "Ten lords a-leaping,",
    "Nine ladies dancing,",
    "Eight maids a-milking,",
    "Seven swans a-swimming,",
    "Six geese a-laying,",
    "Five gold rings,",
    "Four calling birds,",
    "Three French hens,",
    "Two turtle doves,",
    "And a partridge in a pear tree.",
    "On the eleventh day of Christmas,",
    "my true love sent to me",
    "Eleven pipers piping,",
    "Ten lords a-leaping,",
    "Nine ladies dancing,",
    "Eight maids a-milking,",
    "Seven swans a-swimming,",
    "Six geese a-laying,",
    "Five gold rings,",
    "Four calling birds,",
    "Three French hens,",
    "Two turtle doves,",
    "And a partridge in a pear tree.",
    "On the twelfth day of Christmas,",
    "my true love sent to me",
    "Twelve drummers drumming,",
    "Eleven pipers piping,",
    "Ten lords a-leaping,",
    "Nine ladies dancing,",
    "Eight maids a-milking,",
    "Seven swans a-swimming,",
    "Six geese a-laying,",
    "Five gold rings,",
    "Four calling birds,",
    "Three French hens,",
    "Two turtle doves,",
    "And a partridge in a pear tree!"
];

fn main() {
    println!("Enter a digit to get the lyrical line from 'A Christmas Carol'"); 
    let mut input: String = String::new();
    
    loop {
        io::stdin().read_line(&mut input).expect("Invalid input!");
    
        let guess: usize = match input.trim().parse() {
            Ok(num) => num,
            Err(_) => 0,
        };

        if (guess > 102) || (guess <= 0) { 
            println!("Failed number input, try a real number between 1 and 102");
            input.clear();
            println!("New digit for new line..");
            continue;
        };
        let result: &str = get_lyric(guess);
        println!("Lyric: '{}'", result);

        input.clear();
        println!("New digit for new line..");
    }  
}

fn get_lyric(num: usize) -> &'static str {
    ARR[num - 1]
}
