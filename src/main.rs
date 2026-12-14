fn main() {
    let quantity: u32 = 3;
    let unit_price: u64 = 5000;
    let subtotal = calculate_subtotal(quantity, unit_price);
    let discount = calculate_discount(subtotal);
    let total: u64 = subtotal - discount;
    let mut client_name = String::from("Panadería los Aromos");
    let original_name = &client_name;

    println!("Nombre Original: {}", original_name);

    show_client(&client_name);
    append_client_name(&mut client_name);
    
    println!("Preparando cotización para: {client_name}");
    println!("Subtotal: {}", subtotal);
    println!("Discount: {}", discount);
    println!("Total: {}", total);
}

/*
    Función calculo sub total
**/
fn calculate_subtotal(quantity: u32, unit_price: u64) -> u64 {
    u64::from(quantity) * unit_price
}

/*
    Función calculo descuento
**/
fn calculate_discount(subtotal: u64) -> u64  {
    if subtotal >= 10000 {
        2000
    } else {
        0
    }
}

/*
    Función muestra nombre cliente
**/
fn show_client(client_name: &str) {
    println!("Cliente: {}", client_name);
}

/*
    Función agrega nombre cliente
**/
fn append_client_name(client_name: &mut String) {
    client_name.push_str(" SPA");
}