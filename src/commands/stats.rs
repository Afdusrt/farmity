use srclib::fetch;
use srclib::get_populated_userlbs_from_id;
//use serenity::model::channel::Message;
//use serenity::prelude::*;

pub fn run(args: &[&str]) -> Result<String, Box<dyn std::error::Error>> {
	if args.len() != 1 {
		return Err("usage: !stats username".into())
	}
	
	let username = args[0];
	
	let v: serde_json::Value = serde_json::from_str(&fetch(&format!("https://speedrun.com/api/v1/users/{}", username))?)?;
	
	let user_id = &v["data"]["id"].as_str().unwrap();
	
	//let data: LeaderboardResponse = serde_json::from_str(&fetch(&format!("https://speedrun.com/api/v2/GetUserLeaderboard?userId={}", id))?)?;
	let userlb_populated = get_populated_userlbs_from_id(&user_id, None)?;
	
	let mut out = String::new();
	//out.push_str(&format!("{} stats\n", userlb_populated.name));
	let leaderboards = userlb_populated.lbs;
	for lb in leaderboards {
		out.push_str(&format!(
			"`{:<30}: {:>4}`\n",
			lb.name,
			lb.value.score()
		));
	}
	
	Ok(out)
}
