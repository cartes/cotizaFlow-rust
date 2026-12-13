fn main() {
    let quantity: u32 = 3;
    let unit_price: u64 = 5000;
    let subtotal = calculate_subtotal(quantity, unit_price);
    println!("Subtotal: {}", subtotal);
}

fn calculate_subtotal(quantity: u32, unit_price: u64) -> u64 {
    u64::from(quantity) * unit_price
}