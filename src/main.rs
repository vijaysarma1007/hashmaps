use std::collections::HashMap;

use std::collections::HashSet;

fn main() {
    let mut menu: HashMap<String, f64> = HashMap::new();
    menu.insert(String::from("Burger"), 19.99);
    menu.insert(String::from("Tuna"), 13.99);
    menu.insert(String::from("Pizza"), 26.49);

    let mut country_capital = HashMap::<&str, &str>::new();

    println!("{:#?}", menu);

    let data = [("Bobby", 7), ("Grant", 4), ("Ben", 6)];
    let mut years_at_company = HashMap::from(data);
    println!("{:?}", years_at_company);

    let res = years_at_company.remove("Ben");
    println!("{:?}", res);
    println!("{}", res.unwrap());
    println!("{:?}", years_at_company);

    let mut coffee_pairings: HashMap<&str, &str> = HashMap::new();
    let drink = String::from("Latte");
    let milk = String::from("Oat Milk");
    coffee_pairings.insert(&drink, &milk);
    coffee_pairings.insert("Flat White", "Almond Milk");
    coffee_pairings.insert("Latte", "Pistachio Milk");
    println!("{}", coffee_pairings.len());
    println!("{}", milk);
    println!("{:?}", coffee_pairings);

    coffee_pairings.entry("Cappuccino").or_insert("Goat milk");

    println!("{:?}", coffee_pairings);

    let value = coffee_pairings
        .get("Flat White")
        .copied()
        .unwrap_or("Unknown milk");

    let mut concert_queue: HashSet<&str> = HashSet::new();

    println!("{:?}", concert_queue);

    concert_queue.insert("Molly");
    concert_queue.insert("Megan");
    println!("{:?}", concert_queue);
    println!("{}", concert_queue.len());

    concert_queue.insert("Molly");
    println!("{:?}", concert_queue);
    println!("{}", concert_queue.len());

    println!("{}", concert_queue.remove("Megan"));
    println!("{}", concert_queue.remove("Franny"));
    println!("{:?}", concert_queue);

    println!("{}", concert_queue.contains("Megan"));

    println!("{:?}", concert_queue.get("Molly"));

    let mut concert_queue: HashSet<&str> = HashSet::new();
    let mut movie_queue: HashSet<&str> = HashSet::new();

    concert_queue.insert("Boris");
    concert_queue.insert("melissa");

    movie_queue.insert("Boris");
    movie_queue.insert("Phil");

    println!("{:?}", concert_queue.union(&movie_queue));

    println!("{:?}", concert_queue.difference(&movie_queue));
    println!("{:?}", movie_queue.difference(&concert_queue));
    
    println!("{:?}", concert_queue.symmetric_difference(&movie_queue));
    println!("{:?}", movie_queue.symmetric_difference(&concert_queue));
    
    println!("{:?}", concert_queue.is_disjoint(&movie_queue));
    println!("{:?}", movie_queue.is_disjoint(&concert_queue));
    
    println!("{:?}", concert_queue.is_subset(&movie_queue));
    println!("{:?}", movie_queue.is_subset(&concert_queue));
    
    println!("{:?}", concert_queue.is_superset(&movie_queue));
    println!("{:?}", movie_queue.is_superset(&concert_queue));
    
}
