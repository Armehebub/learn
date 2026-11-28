pub struct Student {

    stu_name:String,
    stu_age:u32,
    stu_roll:u32,

}
impl Student {

    fn new(stu_name:String,stu_age:u32,stu_roll:u32) -> Self {
        Self { stu_name, stu_age, stu_roll }
    }

    fn print_all(self){
        println!("{}",self.stu_name);
        println!("{}",self.stu_age);
        println!("{}",self.stu_roll);
    }
    
}

fn main() {

   //
   let  t  = Student::new(String::from("Mehebub"), 24, 6656546);
   let  f  = Student::new(String::from("gg"), 24, 6656546);
   let  g  = Student::new(String::from("f"), 24, 6656546);
   let  y  = Student::new(String::from("dfss"), 24, 6656546);

    let mut v:Vec<Student> = Vec::new();



    v.push(t);
    v.push(f);
    v.push(g);
    v.push(y);

    for x in v {

       x.print_all();
    }





  


       
   
   

}
