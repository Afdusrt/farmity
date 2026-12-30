pub struct Command {
	pub invocation: &'static str,
	pub run: fn(&[&str]) -> Result<String, Box<dyn std::error::Error>>,
	//pub special_reply: bool
}

pub mod stats;
pub mod gamestats;
pub mod platforms;
pub mod checkcombo;
pub mod joinroom;

pub const COMMANDS: &[Command] = &[
	
    Command {
        invocation: "!stats",
        run: stats::run,
        //special_reply: true
    },
    Command {
        invocation: "!gamestats",
        run: gamestats::run,
    },
    Command {
        invocation: "!platforms",
        run: platforms::run,
    },
    Command {
		invocation: "!checkcombo",
		run: checkcombo::run
	},
    Command {
		invocation: "!joinroom",
		run: joinroom::run
	}
];
