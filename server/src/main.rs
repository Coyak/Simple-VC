use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        State,
    },
    response::Response,
    routing::get,
    Router,
};
use futures_util::{SinkExt, StreamExt};
use std::sync::Arc;
use tokio::sync::broadcast;

struct AppState {
    tx: broadcast::Sender<String>, 
}

#[tokio::main]
async fn main() {
    let (tx, _rx) = broadcast::channel(100);
    let app_state = Arc::new(AppState { tx });

    let app = Router::new()
        .route("/ws", get(ws_handler))
        .with_state(app_state);
    
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("Servidor Signaling (Sala Global) escuchando en 127.0.0.1:3000");

    axum::serve(listener, app).await.unwrap();
}

async fn ws_handler(ws: WebSocketUpgrade, State(state): State<Arc<AppState>>) -> Response {
    ws.on_upgrade(move |socket| handle_socket(socket, state))
}

async fn handle_socket(socket: WebSocket, state: Arc<AppState>) {
    println!("¡Un nuevo cliente entró a la sala!");

    let mut receiver_del_canal = state.tx.subscribe();
    let (mut sender, mut receiver) = socket.split();

    let mut enviar_mensajes = tokio::spawn(async move {
        while let Ok(msg) = receiver_del_canal.recv().await {
            if sender.send(Message::Text(msg.into())).await.is_err() {
                break;
            }
        }
    });

    let tx = state.tx.clone();
    let mut recibir_mensajes = tokio::spawn(async move {
        while let Some(Ok(Message::Text(texto))) = receiver.next().await {
            // SOLUCIÓN: Convertimos el texto a String
            let _ = tx.send(texto.to_string()); 
        }
    });

    tokio::select! {
        _ = (&mut enviar_mensajes) => recibir_mensajes.abort(),
        _ = (&mut recibir_mensajes) => enviar_mensajes.abort(),
    }

    println!("Un cliente se ha desconectado.");
}