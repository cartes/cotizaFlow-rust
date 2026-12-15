fn main() {
    let quantity: u32 = 3;
    let unit_price: u64 = 5000;
    let subtotal = calculate_subtotal(quantity, unit_price);
    let discount = calculate_discount(subtotal);
    let total: u64 = subtotal - discount;

    let mut client = Client {
        id: 1,
        tenant_id: 1,
        name: String::from("Juanito Perez"),
        rut: String::from("12345678-9"),
        email: String::from("correo@example.com"),
    };

    client.show();
    client.append_suffix(" sPa");

    println!("Preparando cotización para: {}", client.name);
    println!("Subtotal: {}", subtotal);
    println!("Discount: {}", discount);
    println!("Total: {}", total);
    println!("Email: {}", client.email);
    println!("Rut: {}", client.rut);
    println!("Tenant id: {}", client.tenant_id);
    println!("Id: {}", client.id);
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
fn calculate_discount(subtotal: u64) -> u64 {
    if subtotal >= 10000 { 2000 } else { 0 }
}

struct Client {
    id: u64,
    tenant_id: u64,
    name: String,
    rut: String,
    email: String,
}

impl Client {
    fn show(&self) {
        println!("Cliente: {}", self.name);
    }

    fn append_suffix(&mut self, suffix: &str) {
        self.name.push_str(suffix);
    }
}
