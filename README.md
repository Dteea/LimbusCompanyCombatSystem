**Doney Tran**  
**12/6/26**  
**CS423**  
**Limbus Company Combat System**  

## Description

This project is meant to recreate some of the aspects of gameplay, mainly the combat in Limbus Company, written in Rust. It is terminal based, and the game will prompt you with choices to choose from. An example can be found in `example_game.txt`. A battle is randomly generated and you will control the characters on your team, choosing to attack the enemies. You will arrive at victory when you have defeated all your foes, but choose your actions wisely!

## Instructions 

Assuming you have the cargo tools all installed (However you installed default Rust), you can clone this project and navigate to the src directory and run.  
**Running with cargo:** `cargo run` or `cargo run --release` while working on your project.  
**To build:** `cargo build --release`  
The Rand crate and colored crates were used in this project. To tweak some of the parameters of the randomess, you can do so in the source code. I plan on eventually making it easier to tweak.

## Testing

There are just a few tiny tests in most of the files. The major testing was running the program over and over and playing through the battle which took a while. A lot of the major bugs were found there and should be cleaned up now, but I can't give you a guarantee on that. I'm also not really experienced with testing or knowing what tests are good, it is just from whatever I have learned and seen so far.  
"This game is a 1 out of 10, unoptimized, and I can't see the colors" -My very non-coding-tech friend

## Lessons

I'll just get out what didn't work. The proposal I started with which you can look at was not enough to prepare me working throughout this project. I really didn't plan out enough of what I was going to do which lead to changing things while I was coding. It slowed me down and I also got a bit sidetracked. I think it is also just what happens when taking the iterative approach, I kept adding, testing, changing, and repeating that. I also had in my proposal to try and use the bevy engine, you can see it with my first few commits, but I went over my head with what I'm capable of which wasted a bit of developing time and also having to rethink how this project works. I thought of also bringing in a crate to help with the ui and terminal stuff to make it easier for the user, but I left that for the future.  
Design was also something that didn't work out too well for me. Part of that was thinking that what I see in gameplay is the same as the logic behind the game. (Found out the hard way 🙁) I took a really long time trying to come up with how the clashes were supposed to work, but eventually got it to a point that seems to work for my particular case. I really wanted to do the stagger system and also the status effects, but I scrapped it and put it off to the side to focus on getting the base stuff to work first which is the end point currently for this project. It would require a lot more planning of future things which would take really long to figure out, as this is my first time creating something like this.  
The minor pitfalls were more Rust specific; finding, learning, and using new methods, the pesky Rust borrow checker, organizing the project files, etc. A lot of fun when it works, not so much when it doesn't.  
I also was not using the best practices as I should've been, really should be returning something from every function.

I think what worked out in the end was keeping things very basic and simple. Throughout the project, I had a lot of feature creep that I was thinking about when coding, but decided not to add that which really helped with not sidequesting and spending time on those. If I tried doing those, I know now that it would take a realllllly long time, especially experiencing learning Rust, there are so many things you are able to do. This idea for the project was always something that I wanted to work on so that helped with staying motivated to finish and do as best as I could. I said I was iterating throughout the project which I think also paid off because that is how I ended up with the action system which was basically the functionallity I wanted for the game. You might be able to also see it in the commits. It is ugly, but its a mix-mash of laying the code down, seeing if there is a better way to write this, trying it out, and then giving the go to use it if it works the same way.
I really love the built in tools for running, checking, testing, and building Rust programs. A lot of the errors or warnings I got were really well described and that made debugging a lot quicker than if I used a different language. 

## Result

I think I have a decent build of my first version of a "finished" project without any major errors or warnings, it may still be buggy regardless since testing it is a bit difficult when the game relies heavily on RNG. I think I am happy with how my project turned out even though I encountered some major roadblocks in decision making. I couldn't get to some of the things in my proposal, but those are some things I want to work on in the future which will complete the full combat experience. I need to work on OOP and API stuff because I am terrible at it so maybe a good refactor in the future is also something.

## Sources

AI use was limited to asking for simple unit tests (It was ok, most of my unit tests are handwritten besides like 2 or 3), questions on the Rust Programming Language and light examples on how things like methods for traits are used, common methods for vectors, iterators, fixing errors, etc. An example was that I had encountered some displaying issues, and I pasted in the error log which gave me a bit of more info to work with. I found out that I was using the wrong team to display what I intended to. Got the left and right team mixed up a lot on this project.  
Another one was asking how enumeration worked and what I could do with it as I've seen it used before and it really works well with my design.
Besides that, the rest was looking at the Rust official Documentation and Limbus Company the original game as a reference to design the project.

