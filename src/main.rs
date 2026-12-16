fn main() {
    let quantity: u32 = 3;
    let unit_price: u64 = 5000;
    let subtotal = calculate_subtotal(quantity, unit_price);
    let discount = calculate_discount(subtotal);
    let total: u64 = subtotal - discount;

    let mut client = Client::new(
        1,
        1,
        String::from("Juanito Perez"),
        String::from("12345678-9"),
        String::from("correo@example.com"),
    );
    let status: QuoteStatus = QuoteStatus::Draft;
    let statuses = [
        QuoteStatus::Draft,
        QuoteStatus::Scheduled,
        QuoteStatus::PendingCustomer,
        QuoteStatus::Accepted,
        QuoteStatus::Rejected,
    ];

    let mut items: Vec<QuoteItem> = Vec::new();
    items.push(QuoteItem::new(1, "Desarrollo web".to_string(), 1, 350000));
    items.push(QuoteItem::new(2, "Hosting mensual".to_string(), 12, 5000));
    items.push(QuoteItem::new(3, "Correo corporativo".to_string(), 3, 5000));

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
    println!("Estado: {}", status.label());
    println!("Editable: {}", status.is_editable());

    for status in &statuses {
        println!("{} - Editable: {}", status.label(), status.is_editable());
    }

    let mut total = 0;
    for item in &items {
        let item_subtotal = item.subtotal();
        println!(
            "id: {} - {} - Cantidad: {} - Precio unitario: {} - Subtotal {}",
            item.id, item.description, item.quantity, item.unit_price, item_subtotal,
        );

        total += &item_subtotal;
    }
    println!("Cantidad de items: {}", items.len());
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
    fn new(id: u64, tenant_id: u64, name: String, rut: String, email: String) -> Self {
        Self {
            id,
            tenant_id,
            name,
            rut,
            email,
        }
    }

    fn show(&self) {
        println!("Cliente: {}", self.name);
    }

    fn append_suffix(&mut self, suffix: &str) {
        self.name.push_str(suffix);
    }
}

/// Estados de cotizaciones
///   

enum QuoteStatus {
    Draft,
    Scheduled,
    PendingCustomer,
    Accepted,
    Rejected,
}

/// Implementación de métodos para QuoteStatus
impl QuoteStatus {
    fn label(&self) -> &str {
        match self {
            Self::Draft => "Borrador",
            Self::Scheduled => "Programada",
            Self::PendingCustomer => "Pendiente",
            Self::Accepted => "Aceptada",
            Self::Rejected => "Rechazada",
        }
    }
    fn is_editable(&self) -> bool {
        matches!(self, Self::Draft | Self::Scheduled | Self::PendingCustomer)
    }
}

/// Items de cotización
struct QuoteItem {
    id: u64,
    description: String,
    quantity: u32,
    unit_price: u64,
}

impl QuoteItem {
    fn new(id: u64, description: String, quantity: u32, unit_price: u64) -> Self {
        Self {
            id,
            description,
            quantity,
            unit_price,
        }
    }

    fn subtotal(&self) -> u64 {
        self::calculate_subtotal(self.quantity, self.unit_price)
    }
}
