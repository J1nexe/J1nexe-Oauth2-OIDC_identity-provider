use laravel::queue::{Queueable, job};

#[derive(Queueable)]
pub struct RegisterUserJob{
    pub username: String,
    pub password: String,
}

#[job]
impl RegisterUserJob{   
    pub async fn handle(self){
        
    }
}