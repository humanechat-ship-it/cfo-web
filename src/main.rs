use actix_files::Files; 
use actix_web::{ App as ActixApp, HttpServer, HttpResponse, web, Error };
use futures_util::TryStreamExt;
use std::fs::File;
use std::process::Command;
use std::io::Write;
use std::env;
use std::path::{PathBuf, Path};
use uuid::Uuid;
use actix_multipart::Multipart;
use leptos_actix::{generate_route_list, LeptosRoutes};
use leptos::prelude::{get_configuration, LeptosOptions};

mod app;
use app::{App, shell};

mod converter;
use converter::process_conversion;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let port = env::var("PORT").unwrap_or_else(|_| "8080".to_string());
    let addr = format!("0.0.0.0:{}", port);
    println!("Running on {}", addr);

    let routes = generate_route_list(App);
    let conf = get_configuration(None).unwrap();
    let leptos_options = conf.leptos_options;

    HttpServer::new(move || {
        ActixApp::new()
            .app_data(web::Data::new(leptos_options.clone()))
            .service(Files::new("/pkg", "./target/site/pkg"))
            .leptos_routes(routes.clone(), {
                let leptos_options = leptos_options.clone();
                move || shell(leptos_options.clone())
            }) 
            .service(web::scope("/api")
                .route("/convert", web::post().to(api_convert))
            )
    })
    .bind(&addr)?
    .run()
    .await
}

async fn api_convert(mut payload: Multipart) -> Result<HttpResponse, Error> {
    let mut file_data = Vec::new();
    let mut filename = String::new();
    let mut target = String::new();

    while let Ok(Some(mut field)) = payload.try_next().await {
        let name = field.name().unwrap_or("").to_string();
        if name == "file" {
            filename = field.content_disposition()
                .and_then(|cd| cd.get_filename())
                .unwrap_or("file")
                .to_string();
                
            while let Some(chunk) = field.try_next().await? {
                file_data.extend_from_slice(&chunk);
            }
        } else if name == "target" {
            if let Ok(Some(chunk)) = field.try_next().await {
                target = String::from_utf8(chunk.to_vec()).unwrap_or_else(|_| "pdf".into());
            }
        }
    }

    if filename.is_empty() || target.is_empty() {
        return Ok(HttpResponse::BadRequest().body("Missing file or target format"));
    }

    // Prepare the final download name: "original_stem.target_ext"
    let stem = Path::new(&filename)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("file");
    let final_download_name = format!("{}.{}", stem, target.to_lowercase());

    match converter::process_conversion(file_data, &filename, &target) {
        Ok(result) => {
            Ok(HttpResponse::Ok()
                .append_header(("Content-Disposition", format!("attachment; filename=\"{}\"", final_download_name)))
                .body(result))
        }
        Err(e) => Ok(HttpResponse::InternalServerError().body(e))
    }
}
