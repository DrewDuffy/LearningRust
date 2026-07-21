struct BankAccount{
    name: String,
    balance: f64,
    active: bool
}
impl BankAccount{
    fn check_balance(&self) {
        if self.active == true {
            println!("{}'s account balance is ${:.2}", self.name, &self.balance);
        } else {
            println!("This account is not active!");
        }
    }

}
fn main() {
    let user1 = BankAccount {
        name: String::from("Drew"),
        balance: 1234.59,
        active: true
    };
    BankAccount::check_balance(&user1);

}
