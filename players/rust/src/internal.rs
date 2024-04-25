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
    Bush = 3,
    Spawn = 4,
    Zone = 5
}

impl TileType{
    pub fn is_walkable(&self) -> bool{
        match self{
            TileType::Empty => true,
            TileType::Bush => true,
            TileType::Spawn => true,
            TileType::Zone => true,
            _ => false
        }
    }
}

#[derive(Hash, PartialEq, Eq, Clone, Copy, Debug)]
pub struct Point{
    pub x : i32,
    pub y : i32
}

impl std::ops::Add<Point> for Point {
    type Output = Point;

    fn add(self, other: Point) -> Point {
        Point {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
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
            x if x==TileType::Spawn as u32 => Ok(TileType::Spawn),
            x if x==TileType::Zone as u32 => Ok(TileType::Zone),
            _ => Err(())
        }
    }
}

impl TryFrom<u32> for BulletClass{
    type Error = ();
    fn try_from(value: u32) -> Result<Self, Self::Error> {
        match value{
            x if x==BulletClass::BasicBullet as u32 => Ok(BulletClass::BasicBullet),
            _ => Err(())
        }
    }
}
pub struct Map{
    pub width : usize,
    pub height : usize,
    pub fields : HashMap<Point, TileType>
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
    pub fn get_field(&self, position : Point) -> TileType{
        self.fields[&position]
    }
    pub fn is_valid(&self, position : Point) -> bool{
        position.x >= 0 && position.x < self.width as i32 && position.y >= 0 && position.y < self.height as i32
    }
}

pub struct MyBot{
    pub class : BotClass,
    pub team_id : u32,
    pub position : Point,
    pub hp : u32,
    pub shoot_cooldown : u32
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
    pub position : Point,
    pub class : BotClass,
    pub team_id : u32
}

pub enum BulletClass{
    BasicBullet = 1
}

pub struct Vec2D{
    pub x : f32,
    pub y : f32
}

pub struct Bullet{
    pub position : Vec2D,
    pub direction : Point,
    pub target : Point,
    pub speed : f32,
    pub ttl : u32,
    pub damage : f32,
    pub bullet_type : BulletClass,
    pub team_id : u32
}

pub struct Ping{
    pub position : Point,
    pub value : u32,
    pub bot_id : u32
}

#[derive(Debug)]
pub struct SpawnPoint{
    pub position : Point,
    pub team_id : u32
}

#[derive(Debug)]
pub struct SpawnInfo{
    pub bot_id : u32,
    pub team_id : u32,
    pub spawn_positions : Vec<SpawnPoint>
}

impl SpawnInfo {
    fn new() -> Self{
        Self{
            bot_id : 0,
            team_id : 0,
            spawn_positions : Vec::new()
        }
    }
}

pub struct Zone{
    pub center : Point,
    pub radius : u32,
    pub score : u32
}

fn read_map(_lines : usize) -> Map {
    let_readln!(let width : usize, let height : usize);

    let mut fields = HashMap::new();

    for y in 0..height{
        let mut str = String::new();

        io::stdin().read_line(&mut str).expect("Could not read map line");

        for (x, tile) in str.trim().split(" ").enumerate(){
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
    let mut res = vec![];

    for _ in 0..lines{
        let_readln!(let curx : f32, let cury : f32 , let dirx : i32,
            let diry : i32, let targetx : i32, let targety : i32,
            let speed : f32, let ttl : u32, let damage : f32,
            let bullet_type : u32, let team_id : u32);

        let position = Vec2D{x : curx, y : cury};
        let direction = Point{x : dirx, y : diry};
        let target = Point{x : targetx, y : targety};

        let bullet_type = BulletClass::try_from(bullet_type).expect("Invalid bullet class");

        let bullet = Bullet{
            position,
            direction,
            target,
            speed,
            ttl,
            damage,
            bullet_type,
            team_id
        };

        res.push(bullet);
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

fn read_zones(lines : usize) -> Vec<Zone>{
    let mut res = vec![];

    eprintln!("{lines}");

    for _ in 0..lines{
        let_readln!(let x : i32, let y : i32, let radius : u32, let score : u32);
        eprintln!("{lines} {x} {y} {radius} {score}");

        let center = Point{x,y};

        let zone = Zone{center, radius, score};

        res.push(zone);
    }
    res
}

fn read_spawn_info(lines : usize) -> SpawnInfo{
    let mut spawn_positions = vec![];

    let_readln!(let bot_id : u32, let team_id : u32);

    for _ in 0..lines-1{
        let_readln!(let x : i32, let y : i32, let team_id : u32);

        let position = Point{x,y};

        let spawn = SpawnPoint{position, team_id};

        spawn_positions.push(spawn);
    }
    SpawnInfo{
        bot_id,
        team_id,
        spawn_positions
    }
}

pub struct World{
    pub map : Map,
    pub my_bot : MyBot,
    pub visible_positions : HashSet<Point>,
    pub bots : Vec<OtherBot>,
    pub bullets : Vec<Bullet>,
    pub pings : Vec<Ping>,
    pub spawn_info : SpawnInfo,
    pub zones : Vec<Zone>,
    pub round : u32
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
            spawn_info : SpawnInfo::new(),
            zones : Vec::new(),
            round: 0
        }
    }
}


fn parse_init() -> (Map, SpawnInfo, Vec<Zone>){
    let mut map : Option<Map> = Option::None;
    let mut spawn_info = Option::None;
    let mut zones = Option::None;

    loop{
        let mut s = String::new();
        io::stdin().read_line(&mut s).expect("Failed to read init");

        if s == ".\n" {break}

        let_scan!(s; (let tp : Word<String>, let lines : usize));


        match tp.as_str(){
            "MAP" => map = Some(read_map(lines)),
            "SPAWN_INFO" => spawn_info = Some(read_spawn_info(lines)),
            "ZONES" => zones = Some(read_zones(lines)),
            _ => ()
        }

    }

    let map = map.expect("No map received");
    let spawn_info = spawn_info.expect("No spawn info received");
    let zones = zones.expect("Zones not received");
    (map, spawn_info, zones)
}

fn process_init(bot : &mut Bot, world : &mut World, turn : u32){
    let (map, spawn_info, zones) = parse_init();
    world.map = map;
    world.spawn_info = spawn_info;
    world.zones = zones;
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
            "ZONES" => world.zones = read_zones(lines),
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
        println!("PING {x} {y} {value}");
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