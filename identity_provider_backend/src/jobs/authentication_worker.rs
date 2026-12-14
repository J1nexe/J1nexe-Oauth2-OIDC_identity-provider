use laravel::prelude::*;

pub async fn auth_worker(username: String, password: String){
    println!("Authenticating user {}", username);
    
}