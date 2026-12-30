use srclib::fetch;
use srclib::LeaderboardResponse;
//use serenity::model::channel::Message;
//use serenity::prelude::*;

pub fn run(args: &[&str]) -> Result<String, Box<dyn std::error::Error>> {
	if args.len() != 1 {
		return Err("usage: !platforms username".into())
	}
	
	let username = args[0];
	
	let v: serde_json::Value = serde_json::from_str(&fetch(&format!("https://speedrun.com/api/v1/users/{}", username))?)?;
	
	let user_id = &v["data"]["id"].as_str().unwrap();
	
	let mut data: LeaderboardResponse = serde_json::from_str(&fetch(&format!("https://speedrun.com/api/v2/GetUserLeaderboard?userId={}", user_id))?)?;

	let mut out = String::new();
	data.platforms.sort_by_key(|a| a.url.to_lowercase());
	out.push_str(&format!("{}: ", data.platforms.len()));
	for platform in data.platforms {
		out.push_str(&format!(
			"{}, ",
			platform.url,
		));
	}
	
	Ok(out)
}
