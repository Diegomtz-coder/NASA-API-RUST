use actix_web::{get, App, HttpResponse, HttpServer, Responder};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct ApodResponse {
    title: String,
    date: String,
    explanation: String,
    url: String,
}

#[get("/apod")]
async fn get_nasa_apod() -> impl Responder {
    let api_url = "https://api.nasa.gov/planetary/apod?api_key=DEMO_KEY";
    let client = reqwest::Client::new();
    
    match client.get(api_url).send().await {
        Ok(response) => {
            if let Ok(apod_data) = response.json::<ApodResponse>().await {
                
                let html_content = format!(
                    r#"
                    <!DOCTYPE html>
                    <html lang="es">
                    <head>
                        <meta charset="UTF-8">
                        <title>NASA APOD Simple</title>
                        <style>
                            body {{ 
                                font-family: sans-serif; 
                                margin: 0; 
                                padding: 20px; 
                                background-color: #051323; 
                            }}
                            .grid-container {{
                                display: grid;
                                grid-template-columns: 1fr 1fr; 
                                gap: 20px; 
                                max-width: 1200px;
                                margin: 0 auto; 
                                background: #a6cbf5;
                                padding: 20px;
                                border-radius: 8px;
                            }}
                            .left-column {{
                                text-align: justify;
                                padding-right: 10px;
                            }}
                            .right-column img {{
                                width: 100%; 
                                height: auto; 
                                border-radius: 10px;
                            }}
                        </style>
                    </head>
                    <body>
                        <div class="grid-container">
                            <div class="left-column">
                                <h1>{}</h1>
                                <h3>Fecha: {}</h3>
                                <p>{}</p>
                            </div>
                            <div class="right-column">
                                <img src="{}" alt="Imagen de la NASA">
                            </div>
                        </div>
                    </body>
                    </html>
                    "#,
                    apod_data.title, apod_data.date, apod_data.explanation, apod_data.url
                );

                HttpResponse::Ok()
                    .content_type("text/html; charset=utf-8")
                    .body(html_content)
                    
            } else {
                HttpResponse::InternalServerError().body("Error al procesar el JSON de la NASA")
            }
        }
        Err(_) => HttpResponse::BadGateway().body("No se pudo conectar con la NASA"),
    }
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("--------------------------------------------------");
    println!("🚀 Servidor Actix Web (HTML Simple) iniciado");
    println!("📡 Accede a: http://localhost:8080/apod");
    println!("--------------------------------------------------");

    HttpServer::new(|| {
        App::new()
            .service(get_nasa_apod)
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}