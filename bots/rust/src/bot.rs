use crate::internal::*;

pub struct Bot{}

impl Bot{

    pub fn new() -> Bot{
        Bot{}
    }
    pub fn init(&mut self, map : &Map, turn : u32) -> BotClass{
       BotClass::ShooterBot
    }

    pub fn turn(&mut self, world : &World) -> Turn{
        let move_turn = Option::Some(MoveTurn::new(Point{x:0, y:0}));
        let shoot_turn = Option::Some(ShootTurn::new(Point{x:0, y:0}));
        Turn{
            move_turn,
            shoot_turn,
            ping_turn : Option::None
        }
    }
}