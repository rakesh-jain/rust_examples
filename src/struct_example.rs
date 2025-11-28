use std::fmt;
#[derive(Debug)]
enum Department{
    FINANCE, 
    HUMAN_RESOURCES, 
    MARKETING,
    SALES, 
    PRODUCTION, 
    INFORMATION_TECHNOLOGY
}

#[derive(Debug)]
struct Address{
    house_num:i32,
    house_name:String,
    city:String,
    district:String,
    state:String,
    zipcode:i32
}

impl Address {
    fn get_address(&self) -> String {
        format!(
            "house_num: {}, house_name: {}, city: {}, district: {}, state: {}, zipcode: {}",
            self.house_num, self.house_name, self.city, self.district, self.state, self.zipcode
        )
    }
}

#[derive(Debug)]
struct Employee{
    emp_id:i32,
    name:String,
    department:Department,
    phone_num:String,
    address:Address
}


impl Employee {
    fn get_details(&self) -> String {
        format!(
            "emp_id: {},\nname: {},\ndepartment: {:?},\nphone_num: {},\naddress: {}",
            self.emp_id,
            self.name,
            self.department,
            self.phone_num,
            self.address.get_address()
        )
    }
}

pub fn example1() {
    let address = Address {
        house_num: 345,
        house_name: String::from("little house"),
        city: String::from("Bangalore"),
        district: String::from("Bangalore"),
        state: String::from("Karnataka"),
        zipcode: 577233,
    };

    let employee = Employee {
        emp_id: 567,
        name: String::from("Rakesh Jain"),
        department: Department::INFORMATION_TECHNOLOGY,
        phone_num: String::from("9686633597"),
        address: address,
    };

    println!("{}", employee.get_details());
}