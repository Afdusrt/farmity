use serenity::async_trait;
use serenity::model::channel::Message;
use serenity::all::EditMessage;
use serenity::model::gateway::Ready;
use serenity::prelude::*;

use std::fs;

mod commands;

struct Handler;
#[async_trait]
impl EventHandler for Handler {
    async fn message(&self, ctx: Context, msg: Message) {
		let parts: Vec<_> = msg.content.split_whitespace().collect();
		
		let invocation = parts[0];
		
		let command = match crate::commands::COMMANDS.iter().find(|command| command.invocation == invocation) {
				Some(res) => res,
				_ => { return }
			};

		let args = &parts[1..];
		
		let mut loading = match msg.reply(&ctx.http, "Loading...").await {
			Ok(m) => m,
			Err(e) => {
				println!("Failed to reply: {e:?}");
				return;
			}
		};
		
		//let mut response = String::new();
		/*
		let mut response;
		
		if command.invocation == "!3joinroom" {
			let mut args2: Vec<String> = args.iter().map(|s| s.to_string()).collect();
			args2.push(msg.id.get().to_string());

			let args2: Vec<&str> = args2.iter().map(|s| s.as_str()).collect();
			//println!("special invocation");
			//args.push(msg.id.get());
			response = match (command.run)(&args2) {
				Ok(res) => res,
				Err(e) => format!("error: {}", e)
			};
		} else {
			response = match (command.run)(&args) {
				Ok(res) => res,
				Err(e) => format!("error: {}", e)
			};
		}*/
		let response = match (command.run)(&args) {
				Ok(res) => res,
				Err(e) => format!("error: {}", e)
			};
		//if !command.special_reply {
		let builder = EditMessage::new().content(response).suppress_embeds(true);
		match loading.edit(&ctx.http, builder).await {
			Ok(_) => { return },
			Err(e) => {
				println!("Failed to edit loading: {e:?}");
				return;
			}
		};
		//}
    }
    
    async fn ready(&self, _: Context, ready: Ready) {
        println!("{} is connected!", ready.user.name);
    }
}

#[tokio::main]
async fn main() {
	
	let config = fs::read_to_string("config.txt").unwrap_or("failed to read config".to_string());
	if config == "failed to read config" {
		eprintln!("failed to read config");
		return
	}
	//println!("{config}");
	let mut token: &str = "";
	//let mut key: &str = "";
	
	config.lines().for_each(|line| if line.contains("bot_token") {
			//println!("{line}");
			(_, token) = line.split_once("=").unwrap_or(("", "invalid config"))
		});
	if token == "invalid config" {
		eprintln!("invalid config");
		return
	}
	
	token = token.trim();
	
	//println!("{key}|{token}");
    let intents = GatewayIntents::GUILD_MESSAGES | GatewayIntents::MESSAGE_CONTENT;

    let mut client = Client::builder(token, intents)
        .event_handler(Handler)
        .await
        .expect("Error creating client");

    if let Err(why) = client.start().await {
        println!("Client error: {:?}", why);
    }
}
