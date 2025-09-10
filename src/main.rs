const TAX_RATE: f64 = 7.25;
type Meters = i32;
const TOUCH_DOWN: i32 = 6;
fn main() {
    let apples = 50;
    let oranges = 14 + 6;
    let _fruits = apples + oranges; // _ is for the unused variables, that is the trick.

    println!("This year my garden has {apples} apples and {oranges} oranges."); // {}
    println!("This year my garden has {0} apples and {1} oranges. Oh, the amount of oranges is {1}.", 
        apples - 10, oranges - 20);

    let mut gym_reps = 10; // mutable
    println!("I plan to do {gym_reps} reps.");

    gym_reps = 15;
    println!("Now I am gonna do {gym_reps} reps.");

    println!("The tax rate is {TAX_RATE}");
    
    let mile_race_length: Meters = 1600;
    let two_mile_race_length: Meters = 3200;
    println!("A one mile race is {mile_race_length} meters long,
        and a two miles race is {two_mile_race_length} meters long!"); 
    
    // Project of the second section
    let season: &str = "summer";

    let mut points_scored: i32 = 28;
    points_scored = 35;

    let event_time: &str = "06:00"; // following is the variable shadowing
    let event_time: i32 = 6;

    println!("Touch down = {TOUCH_DOWN}.");
    println!("My favourite season is {}, and the event time is at {} PM.", season, event_time);
    println!("Scoring {0} points isn't bad, init?", points_scored);
    #[allow(unused_variables)]
    let favorite_drink: &str = water;

}