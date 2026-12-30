use tungstenite::{
	connect,
	Message,
	stream::MaybeTlsStream,
	protocol::WebSocket,
	client::IntoClientRequest
};

use std::sync::mpsc;
use std::net::TcpStream;
//use std::time::Instant;

use uuid::Uuid;

enum JoinResult {
	Host,
	Joined,
}

fn join_room(name: &str, code: &str) -> Result<(JoinResult, WebSocket<MaybeTlsStream<TcpStream>>), Box<dyn std::error::Error>> {
	//hardcoded jackbox endpoint
	let url = format!("wss://ecast-prod-use2.jackboxgames.com/api/v2/rooms/{}/play?role=player&name={}&format=json&user-id={}",
						code, name, Uuid::new_v4() );
	
	let mut request = url.into_client_request()?;
		request.headers_mut().insert("Sec-WebSocket-Protocol", "ecast-v0".parse()?);
		
		//socket, response
	let (mut socket, _) = connect(request)?;
	
	//socket succesfully connected to the endpoint
	//println!("Status: {}", response.status());
	
	//first recieved message has info about whether the room was full / whether the player is host
	let msg = socket.read()?;
	//println!("{}", msg);
	let text = match msg {
		Message::Text(text) => text,
		_ => return Err("unexpected message type".into()),
	};
	
	let json: serde_json::Value = serde_json::from_str(&text)?;
	
	let opcode = json["opcode"].as_str().unwrap_or("invalid str");
	
	match opcode {
		"error" => {
				let jb_error = json["result"]["msg"].as_str().expect("invalid str");
				return Err(jb_error.into())
			},
		"client/welcome" => {
				let joined_players = json["result"]["here"].as_object().expect("invalid jackbox players");
				
				//first player in the lobby is host
				if joined_players.values().len() == 1 {
					return Ok((JoinResult::Host, socket))
				} else {
					return Ok((JoinResult::Joined, socket))
				}
			},
		_ => { return Err("unexpected response type".into()) }
	}
}

fn hosting_logic(text: &str, socket: &mut WebSocket<MaybeTlsStream<TcpStream>>) -> Result<bool, Box<dyn std::error::Error>> {
	//println!("Received: {text}");
	
	let json: serde_json::Value = serde_json::from_str(text)?;
	let opcode = json["opcode"].as_str().unwrap_or("invalid str");
	match opcode {
		"room/exit" => {
			return Ok(false)
		}
		"object" => {
			//version is how many other players there are, jackbox api quirk
			if json["result"]["version"].as_u64().unwrap_or(0) == 7 {
				//println!("host is starting the game.");
				
				let game_start_request: Message = r#"{"seq":3,"opcode":"client/send","params":{"from":2,"to":1,"body":{"startGame":true}}}"#.into();
				socket.send(game_start_request)?;
			}
			/*
			if json["result"]["val"]["state"].as_str().unwrap_or("invalid str") == "Gameplay_logo" {
				*time_start = Some(Instant::now());
			}*/
		}
		_ => {}
	}
	Ok(true)
}

pub fn run(args: &[&str]) -> Result<String, Box<dyn std::error::Error>> {
	if args.len() != 2 {
		return Err("usage: !joinroom code name1,name2,...".into())
	}
	
	let code = args[0].to_uppercase();
	//check if code has numbers or a different length
	if code.len() != 4 || !code.chars().all(|c| c.is_ascii_alphabetic()) {
		return Err("❌ invalid code".into())
	} 
	
	let mut names: Vec<_> = args[1].split(",").collect();
	//cap names at 8
	if names.len() > 8 {
		names = names[0..8].to_vec()
	}
	let name_count = names.len();
	
	let (tx, rx) = mpsc::channel();
	
	for name in names {
		let name = name.to_string();
		let code = code.to_string().to_uppercase();
		
		let tx = tx.clone();
		
		std::thread::spawn(move || {
			//join room sockets for each player, no need to tell quiplash that we killed it, so sockets just close when the thread finishes.
			match join_room(&name, &code) {
				Ok( (join_result, mut socket) ) => {
					match join_result {
						JoinResult::Host => { let _ = tx.send(format!("🥶 `{}` Host! Starting game at 8p", name));
								//let mut time_start: Option<Instant> = None;
								
								loop {
									let msg = match socket.read() {
										Ok(msg) => msg,
										Err(e) => { println!("host socket error: {e}"); continue }
									};
									match msg {
										Message::Text(text) => match hosting_logic(&text, &mut socket) {
												Ok(true) => {},
												Ok(false) => break,
												Err(e) => println!("host died? {e}")
											},
										Message::Ping(_) => continue,
										_ => { println!("jackbox is just doing random bs idk"); break },
									};
								}
							},
						JoinResult::Joined => { let _ = tx.send(format!("✅ `{}`", name));}
					}
				}
				Err(e) => {
					let _ = tx.send(format!("❌ `{}: {}`", name, e));
					println!("{}", e);
				}
			}
		});
	}
	
	let mut outputs: Vec<String> = Vec::new();
	outputs.push(format!("# {}", code));
	
	//get number of sockets(each player gets 1 socket) messages (1 message per socket)
	for _ in 0..name_count {
		let result = rx.recv()?; //blocks execution until it recieves a message
		outputs.push(result)
	}
	//println!("{:?}", outputs);
	let out = outputs.join("\n");
	if out.contains("404 Not Found") {
		Ok("❌ room does not exist".to_string())
	} else {
		Ok(out)
	}	
}
