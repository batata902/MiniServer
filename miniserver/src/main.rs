use std::{collections::HashMap, env, fs};
use axum::{Router};
use serde::Deserialize;
use tokio::net::TcpListener;
use tower_http::services::{ServeFile, ServeDir};
use tower_http::trace::TraceLayer;
use std::process;

#[derive(Deserialize)]
struct ServerConfig {
    host: Option<String>,
    port: Option<usize>,
    routes: HashMap<String, String>,

    #[serde(rename = "static")]
    static_files: Option<HashMap<String, String>>
}

static ERR: &str = "\x1b[31mERR\x1b[m";
static INFO: &str = "\x1b[32mINFO\x1b[m";
static WARN: &str = "\x1b[33mWARN\x1b[m";

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt().with_max_level(tracing::Level::TRACE).init();

    let args: Vec<String> = env::args().collect::<Vec<String>>();

    let config_file: &str;
    if args.len() != 2 {
        println!("{}: Config file was not given, trying ./config.json ...", WARN);
        config_file = "config.json";
    } else {
        config_file = &args[1];
    }

    println!("{}: Reading config file ...", INFO);

    let config_file: String = fs::read_to_string(config_file)
    .unwrap_or_else(|_| {
        show_error(&format!("{}: File {} not found.", ERR, config_file));
        process::exit(1);
    });

    let routes: ServerConfig = serde_json::from_str::<ServerConfig>(&config_file)
    .unwrap_or_else(|_| {
            show_error(&format!("{}: File is not a valid JSON.", ERR));
            process::exit(1);
    });

    let app: Router = register_routes(&routes).await;

    let port: usize = routes.port.unwrap_or(5000);
    let addr: String = format!("{}:{}", 
    routes.host.unwrap_or("0.0.0.0".to_string()),
    port
    );

    let listener: TcpListener = TcpListener::bind(
        &addr
    ).await.unwrap_or_else(|_| {
        show_error(&format!("{}: Can't listen at {}", ERR, addr));
        process::exit(1);
    });

    println!("{}: Server listening at {}", INFO, &addr);

    axum::serve(listener, app).await.unwrap_or_else(|_| {
        show_error(&format!("{}: Couldn't start service", ERR));
        process::exit(1);
    }
    );
}


fn show_error(msg: &str) {
    eprintln!("{}", msg);
}


async fn register_routes(routes: &ServerConfig) -> Router {
    let mut router: Router = Router::new();

    for (route, file) in &routes.routes {
        router = router.route_service(route, ServeFile::new(file));
        println!("{}: Registering route [{}]", INFO, route);
    }

    if let Some(_static) = &routes.static_files {
        for (route, path) in _static {
            router = router.nest_service(&route, ServeDir::new(path));
            println!("{}: Registering static files dir [ {}:{} ]", INFO, route, path);
        }
    }

    router = router.layer(TraceLayer::new_for_http());

    router
}
