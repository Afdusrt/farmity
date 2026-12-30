#![allow(non_snake_case)]
use std::collections::HashSet;

#[derive(Debug, Default)]
pub struct User {
    pub name: String,
    pub areaId: String,
    pub lbs: Vec<Leaderboard>
}

#[derive(Debug)]
pub enum LeaderboardValue {
    Count(usize),
    HashSet( (HashSet<String>, fn(&Run, &mut HashSet<String>) ) ),
    ArrayLen( (usize, fn(&LeaderboardResponse) -> usize) ),
}

impl LeaderboardValue {
    pub fn score(&self) -> usize {
        match self {
            LeaderboardValue::Count(count) => *count,
            LeaderboardValue::ArrayLen((count, _)) => *count,
            LeaderboardValue::HashSet((set, _)) => set.len(),
        }
    }
}

#[derive(Debug)]
pub struct Leaderboard {
	pub name: &'static str,
	pub lb_size: usize,
	pub run_filter: fn(&Run) -> bool,
	pub value: LeaderboardValue
}

#[derive(Debug, serde::Deserialize)]
pub struct LeaderboardResponse {
    pub user: UserFields,
    pub categories: Vec<Category>,
    pub levels: Option<Vec<Level>>,
    pub platforms: Vec<Platform>,
    pub runs: Vec<Run>,
}

#[derive(Debug, serde::Deserialize)]
pub struct Category {
	pub id: String,
	pub name: String
}

#[derive(Debug, serde::Deserialize)]
pub struct Level {
	pub id: String,
	pub name: String
}

#[derive(Debug, serde::Deserialize)]
pub struct Platform {
    pub url: String,
}
#[derive(Debug, serde::Deserialize)]
pub struct UserFields {
    pub name: String,
    pub id: String,
    pub areaId: String,
}

#[derive(Debug, serde::Deserialize)]
pub struct Run {
    pub id: String,
    pub gameId: String,
    pub time: Option<String>,
    pub categoryId: Option<String>,
    pub place: Option<String>,
    pub levelId: Option<String>,
    pub platformId: Option<String>,
    pub verifiedById: Option<String>,
    //date: Option<i64>,
    pub obsolete: Option<bool>,
    pub orphaned: Option<bool>,
    pub playerIds: Vec<String>,
}

pub fn fetch(url: &str) -> Result<String, Box<dyn std::error::Error>> {
	let mut response = ureq::get(url).call()?;

    Ok( response.body_mut().with_config().limit(50 * 1024 * 1024).read_to_string()? )
}

pub fn get_populated_userlbs_from_id(user_id: &str, game_filter: Option<&str>) -> Result<User, Box<dyn std::error::Error>> {
	let data: LeaderboardResponse = serde_json::from_str(&fetch(&format!("https://speedrun.com/api/v2/GetUserLeaderboard?userId={}", user_id))?)?;
	
	let mut lbs = leaderboards_vec();
	
	for run in &data.runs {
		if let Some(game_id_filter) = game_filter {
			if run.gameId != game_id_filter {
				continue
			}
		}
		for lb in &mut lbs {
            if !(lb.run_filter)(run) {
                continue;
            }
            if lb.name == "self-verified-runs" {
				if run.verifiedById == Some(user_id.to_string()) {
					match &mut lb.value {
						LeaderboardValue::Count(count) => {
							*count += 1;
						},
						_ => {}
					}
				}
				
				continue
			}
			
            match &mut lb.value {
                LeaderboardValue::Count(count) => {
                    *count += 1;
                },
                LeaderboardValue::HashSet((set, insert_fn)) => {
					insert_fn(run, set);
                },
				_ => {}
            }
		}
	}
	
	for lb in &mut lbs {
		match &mut lb.value {
			LeaderboardValue::ArrayLen((count, get_len)) => {
				*count = get_len(&data);
			},
			_ => {}
		}
	}
	
	Ok(User {
        name: data.user.name,
        areaId: data.user.areaId,
        lbs,
    })
}

pub fn leaderboards_vec() -> Vec<Leaderboard> {
	
	
	vec![
		Leaderboard {
			name: "self-verified-runs",
			lb_size: 200,
			run_filter: |_| true,
			value: LeaderboardValue::Count(0),
		},
		Leaderboard {
			name: "wr-leaderboards",
			lb_size: 200,
			run_filter: |run| { if run.place == Some("1".to_string()) { true } else { false } },
			value: LeaderboardValue::Count(0),
		},
		Leaderboard {
			name: "runs-leaderboards",
			lb_size: 200,
			run_filter: |_| true,
			value: LeaderboardValue::Count(0),
		},
		Leaderboard {
			name: "games-leaderboards",
			lb_size: 200,
			run_filter: |_| true,
			value: LeaderboardValue::HashSet((
				HashSet::new(),
				|run, set| {
					set.insert(run.gameId.clone());
				},
			)),
		},
		/*
		Leaderboard {
			name: "categories-leaderboards",
			lb_size: 200,
			run_filter: |_| false,
			value: LeaderboardValue::ArrayLen( (0, |data: &LeaderboardResponse| data.categories.as_array().unwrap().len() ) )
		},*/
		Leaderboard {
			name: "categories-leaderboards",
			lb_size: 200,
			run_filter: |_| true,
			value: LeaderboardValue::HashSet((
				HashSet::new(),
				|run, set| {
					if let Some(category_id) = &run.categoryId {
						set.insert(category_id.to_string());
					}
				},
			)),
		},
		Leaderboard {
			name: "wrs-full-game-leaderboards",
			lb_size: 200,
			run_filter: |run| { if run.place == Some("1".to_string()) && run.levelId == None { true } else { false } },
			value: LeaderboardValue::Count(0),
		},
		Leaderboard {
			name: "wrs-il-leaderboards",
			lb_size: 200,
			run_filter: |run| { if run.place == Some("1".to_string()) && !(run.levelId == None) { true } else { false } },
			value: LeaderboardValue::Count(0),
		},
		Leaderboard {
			name: "runs-il-leaderboards",
			lb_size: 200,
			run_filter: |run| { if !(run.levelId == None) { true } else { false } },
			value: LeaderboardValue::Count(0),
		},
		Leaderboard {
			name: "runs-full-game-leaderboards",
			lb_size: 200,
			run_filter: |run| { if run.levelId == None { true } else { false } },
			value: LeaderboardValue::Count(0),
		},
		Leaderboard {
			name: "podiums-leaderboards",
			lb_size: 200,
			run_filter: |run| { if run.place == Some("1".to_string()) || run.place == Some("2".to_string()) || run.place == Some("3".to_string()) { true } else { false } },
			value: LeaderboardValue::Count(0),
		},
		Leaderboard {
			name: "games-with-wrs-leaderboards",
			lb_size: 200,
			run_filter: |run| { if run.place == Some("1".to_string()) { true } else { false } },
			value: LeaderboardValue::HashSet((
				HashSet::new(),
				|run, set| {
					set.insert(run.gameId.clone());
				},
			)),
		},
		Leaderboard {
			name: "obsoletes",
			lb_size: 200,
			run_filter: |run| { if run.obsolete == Some(true) { true } else { false } },
			value: LeaderboardValue::Count(0),
		},
		Leaderboard {
			name: "personal-bests",
			lb_size: 200,
			run_filter: |run| { if !(run.obsolete == Some(true)) { true } else { false } },
			value: LeaderboardValue::Count(0),
		},
		/*
		Leaderboard {
			name: "levels",
			lb_size: 200,
			run_filter: |_| false,
			value: LeaderboardValue::ArrayLen( (0, |data: &LeaderboardResponse| data.levels.as_array().unwrap().len() ) )
		},*/
		Leaderboard {
			name: "levels",
			lb_size: 200,
			run_filter: |_| true,
			value: LeaderboardValue::HashSet((
				HashSet::new(),
				|run, set| {
					if let Some(level_id) = &run.levelId {
						set.insert(level_id.to_string());
					}
				},
			)),
		},
		Leaderboard {
			name: "co-op-partners-leaderboards",
			lb_size: 50,
			run_filter: |_| true,
			value: LeaderboardValue::HashSet((
				HashSet::new(),
				|run, set| {
					if run.playerIds.len() > 1 {
                        for playerid in &run.playerIds {
							if !(playerid.len() > 8) {
								set.insert(playerid.clone());
							}
                        }
                    }
				},
			)),
		},
		Leaderboard {
			name: "platforms",
			lb_size: 50,
			run_filter: |_| false,
			value: LeaderboardValue::HashSet((
				HashSet::new(),
				|run, set| {
					if let Some(platform_id) = &run.platformId {
						set.insert(platform_id.to_string());
					}
				},
			)),
		},
		Leaderboard {
			name: "orphaned-runs",
			lb_size: 50,
			run_filter: |run| { if run.orphaned == Some(true) { true } else { false } },
			value: LeaderboardValue::Count(0),
		},
		Leaderboard {
			name: "platforms-solo",
			lb_size: 50,
			run_filter: |run| { if run.playerIds.len() > 1 { false } else { true } },
			value: LeaderboardValue::HashSet((
				HashSet::new(),
				|run, set| {
					if let Some(platformId) = &run.platformId {
						set.insert(platformId.to_string());
					}
				},
			)),
		},
		Leaderboard {
			name: "categories-fg",
			lb_size: 200,
			run_filter: |run| { if run.levelId == None { true } else { false } },
			value: LeaderboardValue::HashSet((
				HashSet::new(),
				|run, set| {
					if let Some(categoryId) = &run.categoryId {
						set.insert(categoryId.to_string());
					}
				},
			)),
		},
		Leaderboard {
			name: "speedruns-solo",
			lb_size: 200,
			run_filter: |run| { if run.playerIds.len() > 1 { false } else { true } },
			value: LeaderboardValue::Count(0),
		},
		Leaderboard {
			name: "wrs-solo",
			lb_size: 200,
			run_filter: |run| { if (run.playerIds.len() == 1) && (run.place == Some("1".to_string())) { true } else { false } },
			value: LeaderboardValue::Count(0),
		},
		Leaderboard {
			name: "speedruns-coop-fg",
			lb_size: 200,
			run_filter: |run| { if run.levelId == None && run.playerIds.len() > 1 { true } else { false } },
			value: LeaderboardValue::Count(0),
		},
		Leaderboard {
			name: "speedrunsruns-coop-il",
			lb_size: 200,
			run_filter: |run| { if !(run.levelId == None) && run.playerIds.len() > 1 { true } else { false } },
			value: LeaderboardValue::Count(0),
		},
		Leaderboard {
			name: "wrs-coop",
			lb_size: 200,
			run_filter: |run| { if (run.playerIds.len() > 1) && (run.place == Some("1".to_string())) { true } else { false } },
			value: LeaderboardValue::Count(0),
		},
		Leaderboard {
			name: "games-fg-only",
			lb_size: 200,
			run_filter: |run| { if run.levelId == None { true } else { false } },
			value: LeaderboardValue::HashSet((
				HashSet::new(),
				|run, set| {
					set.insert(run.gameId.clone());
				},
			)),
		},
		Leaderboard {
			name: "orphaned-fg-speedruns",
			lb_size: 50,
			run_filter: |run| { if run.orphaned == Some(true) && run.levelId == None { true } else { false } },
			value: LeaderboardValue::Count(0),
		},
		/*
		Leaderboard {
			name: "speedruns-monday",
			lb_size: 100,
			run_filter: |run| { is_weekday(run.date, Weekday::Mon) },
			value: LeaderboardValue::Count(0),
		},
		Leaderboard {
			name: "speedruns-tuesday",
			lb_size: 100,
			run_filter: |run| { is_weekday(run.date, Weekday::Tue) },
			value: LeaderboardValue::Count(0),
		},
		Leaderboard {
			name: "speedruns-wednesday",
			lb_size: 100,
			run_filter: |run| { is_weekday(run.date, Weekday::Wed) },
			value: LeaderboardValue::Count(0),
		},
		Leaderboard {
			name: "speedruns-thursday",
			lb_size: 100,
			run_filter: |run| { is_weekday(run.date, Weekday::Thu) },
			value: LeaderboardValue::Count(0),
		},
		Leaderboard {
			name: "speedruns-friday",
			lb_size: 100,
			run_filter: |run| { is_weekday(run.date, Weekday::Fri) },
			value: LeaderboardValue::Count(0),
		},
		Leaderboard {
			name: "speedruns-saturday",
			lb_size: 100,
			run_filter: |run| { is_weekday(run.date, Weekday::Sat) },
			value: LeaderboardValue::Count(0),
		},
		Leaderboard {
			name: "speedruns-sunday",
			lb_size: 100,
			run_filter: |run| { is_weekday(run.date, Weekday::Sun) },
			value: LeaderboardValue::Count(0),
		},
		*/
		Leaderboard {
			name: "7star-runs",
			lb_size: 100,
			run_filter: |run| { if run.playerIds.contains(&"8qrpwmdj".to_string()) { true } else { false } },
			value: LeaderboardValue::Count(0),
		},
		Leaderboard {
			name: "perfect-quip1-co-op-partners",
			lb_size: 50,
			run_filter: |_| true,
			value: LeaderboardValue::HashSet((
				HashSet::new(),
				|run, set| {
					let mut perfect_quip1_runs = HashSet::new();
					
					for runid in ["zpj48wvz",
"y2o36j6m",
"y2oql37m",
"mk64791z",
"z5q12x5z",
"zg5ngkdy",
"z00nnv9z",
"yldgl4km",
"y613dl1m",
"zx05wo8z",
"z1nkq8ry",
"yw266k2y",
"yjqdd57m",
"yj9rek7z",
"z19w549m"] {
						perfect_quip1_runs.insert(runid);
					}
					
					if perfect_quip1_runs.contains(&run.id.as_str()) && run.playerIds.len() > 1 {
                        for playerid in &run.playerIds {
							if !(playerid.len() > 8) {
								set.insert(playerid.clone());
							}
                        }
                    }
				},
			)),
		},
	]
}
