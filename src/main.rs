use serde::Deserialize;

// Define a struct to map the incoming JSON data
#[derive(Deserialize, Debug)]
struct HttpBinResponse {
    origin: String,
    url: String,
}

#[tokio::main]
async fn main() -> Result<(), reqwest::Error> {
    let url = "https://httpbin.io/get?foo=bar";
    
    // Send the GET request and await the response
    let response: HttpBinResponse = reqwest::get(url)
        .await?
        .json()
        .await?;
        
    println!("Your IP: {}", response.origin);
    println!("Requested URL: {}", response.url);
    
    Ok(())
}

