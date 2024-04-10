use std::collections::{HashMap, HashSet};
use std::io;
use scan_rules::{let_readln, scanner::Word};
use crate::bot::Bot;
use crate::internal::BotClass::ShooterBot;

#[derive(Clone,Copy)]
pub enum TileType{
    Empty = 0,
    Wall = 1,
    Water = 2,
    Bush = 3
}

#[derive(Hash, PartialEq, Eq)]
pub struct Point{
    pub x : i32,
    pub y : i32
}

pub enum BotClass{
    ShooterBot = 1
}

impl TryFrom<u32> for BotClass{
    type Error = ();
    fn try_from(value: u32) -> Result<Self, Self::Error> {
        match value{
            x if x==BotClass::ShooterBot as u32 => Ok(BotClass::ShooterBot),
            _ => Err(())
        }
    }
}
impl TryFrom<u32> for TileType{
    type Error = ();
    fn try_from(value: u32) -> Result<Self, Self::Error> {
        match value{
            x if x==TileType::Empty as u32 => Ok(TileType::Empty),
            x if x==TileType::Wall as u32 => Ok(TileType::Wall),
            x if x==TileType::Water as u32 => Ok(TileType::Water),
            x if x==TileType::Bush as u32 => Ok(TileType::Bush),
            _ => Err(())
        }
    }
}
pub struct Map{
    width : usize,
    height : usize,
    fields : HashMap<Point, TileType>
}

impl Map{
    fn new() -> Self{
        Map{
            width : 0,
            height : 0,
            fields : HashMap::new()
        }
    }
}

impl Map{
    fn get_field(&self, position : Point) -> TileType{
        self.fields[&position]
    }
}

pub struct MyBot{
    class : BotClass,
    team_id : u32,
    position : Point,
    hp : u32,
    shoot_cooldown : u32
}

impl MyBot{
    fn new() -> Self{
        MyBot{
            class : ShooterBot,
            team_id : 0,
            position : Point{ x:0, y:0 },
            hp : 0,
            shoot_cooldown : 0
        }
    }
}

pub struct OtherBot {
    position : Point,
    class : BotClass,
    team_id : u32
}

pub enum BulletClass{
    BasicBullet
}

pub struct Bullet{
    position : Point,
    direction : Point,
    target : Point,
    speed : f32,
    ttl : u32,
    damage : f32,
    bullet_type : BulletClass,
    team_id : u32
}

pub struct Ping{
    position : Point,
    value : u32,
    bot_id : u32
}

fn read_map(_lines : usize) -> Map {
    let_readln!(let width : usize, let height : usize);

    let mut fields = HashMap::new();

    for x in 0..height{
        let mut str = String::new();

        io::stdin().read_line(&mut str).expect("Could not read map line");

        for (y, tile) in str.trim().split(" ").enumerate(){
            let value : u32 = tile.parse().expect("Invalid character in map.");
            let tp = TileType::try_from(value).expect("Illegal tile type in map.");

            let x : i32 = x.try_into().unwrap();
            let y : i32 = y.try_into().unwrap();

            let pos = Point{x, y};

            fields.insert(pos, tp);
        }
    }

    Map{
        width,
        height,
        fields
    }
}

fn read_my_bot(_lines : usize) -> MyBot{
    let_readln!(let x : i32, let y : i32, let class_id : u32, let team_id : u32);
    let_readln!(let hp : u32);
    let_readln!(let shoot_cooldown : u32);

    let position = Point{x, y};
    let class = BotClass::try_from(class_id).expect("Illegal bot class id");

    MyBot{
        class,
        position,
        hp,
        team_id,
        shoot_cooldown
    }
}

fn read_visible_positions(lines : usize) -> HashSet<Point>{
    let mut res = HashSet::new();

    for _ in 0..lines{
        let_readln!(let x : i32, let y : i32);

        let pt = Point{x,y};
        res.insert(pt);
    }
    res
}

fn read_bots(lines : usize) -> Vec<OtherBot> {
    let mut res = vec![];

    for _ in 0..lines{
        let bot = read_bot();

        res.push(bot);
    }

    res
}

fn read_bot() -> OtherBot {
    let_readln!(let x : i32, let y : i32, let class_id : u32, let team_id : u32);

    let class = BotClass::try_from(class_id).expect("Invalid class id.");
    let position = Point{x,y};
    OtherBot {position, class, team_id}
}

fn read_bullets(lines : usize) -> Vec<Bullet>{
    let res = vec![];

    for _ in 0..lines{
        let_readln!(let curx : i32);
        todo!()
    }
    res
}

fn read_pings(lines : usize) -> Vec<Ping>{
    let mut res = vec![];

    for _ in 0..lines{
        let_readln!(let x : i32, let y : i32, let value : u32, let bot_id : u32);

        let position = Point{x,y};

        let ping = Ping{position, value, bot_id};

        res.push(ping);
    }

    res
}

pub struct World{
    map : Map,
    my_bot : MyBot,
    visible_positions : HashSet<Point>,
    bots : Vec<OtherBot>,
    bullets : Vec<Bullet>,
    pings : Vec<Ping>,
    round : u32
}

impl World{
    fn make_empty() -> Self{
        World {
            map: Map::new(),
            my_bot: MyBot::new(),
            visible_positions: HashSet::new(),
            bots: Vec::new(),
            bullets: Vec::new(),
            pings: Vec::new(),
            round: 0
        }
    }
}


fn parse_init() -> Map{
    let mut map : Option<Map> = Option::None;

    loop{
        let mut s = String::new();
        io::stdin().read_line(&mut s).expect("Failed to read init");

        if s == ".\n" {break}

        let_scan!(s; (let tp : Word<String>, let lines : usize));


        match tp.as_str(){
            "MAP" => map = Some(read_map(lines)),
            _ => ()
        }

    }

    let map = map.expect("No map received");
    map
}

fn process_init(bot : &mut Bot, world : &mut World, turn : u32){
    let map = parse_init();
    world.map = map;
    world.round = turn;
    let class = bot.init(&world.map, turn);
    let class_id = class as u32;

    // print class
    println!("{class_id}");
    println!(".");
}
fn parse_turn(world : &mut World, round_number : u32){
    world.round = round_number;
    loop{
        let mut s = String::new();
        io::stdin().read_line(&mut s).expect("Failed to read turn");

        if s==".\n"{
            break;
        }

        let_scan!(s; (let tp : Word<String>, let lines : usize));

        match tp.as_str(){
            "MY_BOT" => world.my_bot = read_my_bot(lines),
            "VISIBLE_POINTS" => world.visible_positions = read_visible_positions(lines),
            "VISIBLE_BOTS" => world.bots = read_bots(lines),
            "VISIBLE_BULLETS" => world.bullets = read_bullets(lines),
            "MAP" => world.map = read_map(lines),
            "PINGS" => world.pings = read_pings(lines),
            _ => ()
        }

    }
}

pub fn mainloop(){
    let mut bot = Bot::new();

    let mut world = World::make_empty();


    loop {
        let_readln!(let tp : Word, let turn_id : u32);

        if tp == "INIT" {
            process_init(&mut bot, &mut world, turn_id);
        }
        if tp == "TURN" {
            process_turn(&mut bot, &mut world, turn_id);
        }
    }
}

fn process_turn(bot : &mut Bot, world : &mut World, turn_id : u32){
    parse_turn(world, turn_id);
    let turn = bot.turn(world);
    turn.print();
}


pub struct MoveTurn{
    position : Point
}

impl MoveTurn{
    fn print(&self){
        let x = self.position.x;
        let y = self.position.y;
        println!("MOVE {x} {y}");
    }
    pub fn new(position : Point) -> Self{
        Self{position}
    }
}

pub struct ShootTurn{
    position : Point
}
impl ShootTurn{
    fn print(&self){
        let x = self.position.x;
        let y = self.position.y;
        println!("SHOOT {x} {y}");
    }
    pub fn new(position : Point) -> Self{
        Self{position}
    }
}

pub struct PingTurn{
    position : Point,
    value : u32
}

impl PingTurn{
    fn print(&self){
        let x = self.position.x;
        let y = self.position.y;
        let value = self.value;
        println!("SHOOT {x} {y} {value}");
    }

    pub fn new(position : Point, value : u32) -> Self{
        PingTurn{position, value}
    }
}

pub struct Turn{
    pub move_turn : Option<MoveTurn>,
    pub shoot_turn : Option<ShootTurn>,
    pub ping_turn : Option<PingTurn>
}

impl Turn{
    fn print(&self){
        if let Some(ref t) = self.move_turn{
            t.print();
        }
        if let Some(ref t) = self.shoot_turn{
            t.print();
        }
        if let Some(ref t) = self.ping_turn{
            t.print();
        }

        println!(".");
    }
}