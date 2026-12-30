use srclib::fetch;
use srclib::LeaderboardResponse;
use srclib::Run;
//use srclib::get_populated_userlbs_from_id;
//use serenity::model::channel::Message;
//use serenity::prelude::*;
use std::collections::HashMap;

const MAX_LENGTH: usize = 1900;

pub fn run(args: &[&str]) -> Result<String, Box<dyn std::error::Error>> {
	if args.len() != 2 {
		return Err("usage: !checkcombo game user1,user2,...".into())
	}

	let gameabbreviation = args[0];
	let g: serde_json::Value = serde_json::from_str(&fetch(&format!("https://speedrun.com/api/v1/games/{}", gameabbreviation))?)?;
	let game_id = &g["data"]["id"].as_str().unwrap();
	
	let user_names: Vec<_> = args[1].split(",").collect();
	let mut user_ids = Vec::new();
	
	for username in &user_names {
		let v: serde_json::Value = serde_json::from_str(&fetch(&format!("https://speedrun.com/api/v1/users/{}", username))?)?;
		let user_id = &v["data"]["id"].as_str().unwrap();
		user_ids.push(user_id.to_string());
	}
	
	let data: LeaderboardResponse = serde_json::from_str(&fetch(&format!("https://speedrun.com/api/v2/GetUserLeaderboard?userId={}", user_ids[0]))?)?;
	
	let mut combo_runs = Vec::new();
			
	for run in data.runs {
		if run.gameId != *game_id {
			continue
		}
		if !( run.playerIds.len() == user_ids.len() ) {
			continue
		}
				
		let mut matched = true;
				
		for player_id in &user_ids {
			if !( run.playerIds.contains(&player_id) ) {
				matched = false;
				break
			}
		}
				
		if !matched {
			continue;
		}	
				
		combo_runs.push(run);
	}
	
	let mut fastest_runs: HashMap<(Option<String>, Option<String>), Run> =
    HashMap::new();

	for run in combo_runs {
		let key = (run.categoryId.clone(), run.levelId.clone());

		match fastest_runs.get(&key) {
			Some(existing_run) => {
				let new_time = run.time.as_deref().unwrap_or("0")
					.trim_end_matches('s')
					.parse::<f64>()?;

				let old_time = existing_run.time.as_deref().unwrap_or("0")
					.trim_end_matches('s')
					.parse::<f64>()?;

				if new_time < old_time {
					fastest_runs.insert(key, run);
				}
			}
			None => {
				fastest_runs.insert(key, run);
			}
		}
	}

	let mut output = String::new();
	let mut displayed_runs = 0;
	for ((category_id, level_id), run) in fastest_runs {
		let category_name = match category_id.as_deref() {
			Some(id) => {
				match data.categories.iter().find(|c| c.id == id) {
					Some(category) => category.name.as_str(),
					None => "Unknown",
				}
			}
			None => "None",
		};
		
		let level_name = level_id.as_deref()
        .and_then(|id| data.levels.as_ref()?
            .iter().find(|l| l.id == id))
        .map(|l| l.name.as_str())
        .unwrap_or("not il");

		/*
		output.push_str(&format!(
			"{} | il: {} | {} | [run](https://www.speedrun.com/{}/runs/{})",
			category_name,
			level_name,
			run.time.as_deref().unwrap_or("0"),
			gameabbreviation,
			run.id,
		));*/
		let entry = format!(
			"{} | {} | {} | [run](https://www.speedrun.com/{}/runs/{})\n",
			category_name,
			level_name,
			run.time.as_deref().unwrap_or("0"),
			gameabbreviation,
			run.id,
		);

		if output.len() + entry.len() > MAX_LENGTH {
			output.push_str(&format!("...and {} more", displayed_runs));
			break;
		}

		output.push_str(&entry);
		displayed_runs += 1;
	}

	if output.is_empty() {
		return Ok("No matching runs found.".to_string());
	}

	Ok(output)
}
