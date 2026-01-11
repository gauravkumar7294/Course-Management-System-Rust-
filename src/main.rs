trait Course{
    fn get_overview(&self)-> String;
}

struct Workshop{
    title: String,
    instructor: String,
    duration: String,
}

struct Seminar{
    title: String,
    speaker: String,
    location: String
}

impl Course for Workshop{
    fn get_overview(&self)-> String{
        format!(
            "Workshop title:{}  Workshop Instructor:{} Workshop duration:{}",
            self.title, self.instructor, self.duration
        )
    }
}

impl Course for Seminar{
    fn get_overview(&self)-> String{
        format!(
            "Workshop title:{} Workshop Speaker:{} Workshop location:{}",
            self.title,self.speaker,self.location
        )
    }
}

fn print_course_overview<T:Course>(course:T){
    println!("{}",course.get_overview());
}

fn main()
{
    let workshop=Workshop{
        title:"Rust".to_owned(),
        instructor:"Gaurav Kumar".to_owned(),
        duration:"2-Day".to_owned(),
      };

    let seminar=Seminar{
        title:"Blockchain".to_owned(),
        speaker:"Gaurav Kumar".to_owned(),
        location:"Raipur".to_owned(),
    };

    print_course_overview(workshop);
    print_course_overview(seminar);
}