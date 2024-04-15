use crate::internal::*;
use rand::prelude::SliceRandom;
use rand::Rng;


pub struct Bot{
    rng : rand::prelude::ThreadRng
}

impl Bot{

    pub fn new() -> Bot{
        Bot{rng : rand::thread_rng()}
    }
    pub fn init(&mut self, map : &Map, turn : u32) -> BotClass{
       BotClass::ShooterBot
    }

    pub fn turn(&mut self, world : &World) -> Turn{
        let my_pos = &world.my_bot.position;
        let dirs = vec![Point{x:1, y:0}, Point{x:-1, y:0}, Point{x : 0, y : 1}, Point{x : 0, y : -1}];
        let move_turn = Option::Some(MoveTurn::new(my_pos + &dirs[self.rng.gen_range(0..4)]));
        let shoot_turn = Option::Some(ShootTurn::new(Point{x: self.rng.gen_range(1..100), y: self.rng.gen_range(1..100)}));
        let ping_turn = Option::Some(PingTurn::new(Point{x: self.rng.gen_range(1..10), y: self.rng.gen_range(1..10)}, self.rng.gen_range(1..6)));
        //let shoot_turn = Option::Some(ShootTurn::new(Point{x: 50, y: 59}));
        Turn{
            move_turn,
            shoot_turn,
            ping_turn
        }
    }
}