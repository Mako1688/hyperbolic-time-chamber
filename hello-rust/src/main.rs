use beryllium::*;

fn main() {
    // println!("Hello, world!");

	//opengl window
	let sdl = Sdl::init(init::InitFlags::EVERYTHING);
	
	//set attributes for opengl context we want to use
	sdl.set_gl_context_major_version(3).unwrap();
	sdl.set_gl_context_major_version(3).unwrap();
	sdl.set_gl_profile(video::GlProfile::Core).unwrap();
	#[cfg(target_os = "windows")]
	{
		sdl
			.set_gl_context_flags(video::GlContextFlags::FORWARD_COMPATIBLE)
			.unwrap();
	}

	//make window
	let win_args = video::CreateWinArgs {
		title: "CODINGGG",
		width: 800,
		height: 600,
		allow_high_dpi: true,
		resizable: true,
		borderless: false,
	};

	let _win = sdl
		.create_gl_window(win_args)
		.expect("couldn't make a window and context");

	//process events loop
	'main_loop: loop {
		//handle events this frame
		while let Some(event) = sdl.poll_events() {
			match event {
				(events::Event::Quit, _) => break 'main_loop,
				_=> (),
			}
		}
		//now the events are clear

		//here's where we could change the world state and draw
	}
	
}

