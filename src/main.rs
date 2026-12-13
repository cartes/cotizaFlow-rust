fn main() {
    let quantity: u32 = 3;
    let unit_price: u64 = 5000;
    let subtotal = calculate_subtotal(quantity, unit_price);
    let discount = calculate_discount(subtotal);
    let total: u64 = subtotal - discount;
    println!("Subtotal: {}", subtotal);
    println!("Discount: {}", discount);
    println!("Total: {}", total);
}

fn calculate_subtotal(quantity: u32, unit_price: u64) -> u64 {
    u64::from(quantity) * unit_price
}

fn calculate_discount(subtotal: u64) -> u64  {
    if subtotal >= 10000 {
        2000
    } else {
        0
    }
}