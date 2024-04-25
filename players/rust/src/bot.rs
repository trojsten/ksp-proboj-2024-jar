use crate::internal::*;
use rand::prelude::SliceRandom;
use rand::Rng;


struct Walkable{
    walkable : Vec<Vec<bool>>,
    width : usize,
    height : usize
}

impl Walkable{
    pub fn new() -> Walkable{
        Walkable{walkable: vec![vec![]], width: 0, height : 0}
    }
    pub fn update(&mut self, map : &Map){
        self.walkable = vec![vec![true; map.width as usize]; map.height as usize];
        self.width = map.width;
        self.height = map.height;
        let mut dirs = vec![];
        for x in -1..=1{
            for y in -1..=1{
                dirs.push(Point{x, y});
            }
        }
        for y in 0..map.height{
            for x in 0..map.width{
                for d in &dirs{
                    let next = Point{x: x as i32 + d.x, y: y as i32 + d.y};
                    if !map.is_valid(next) || !map.get_field(next).is_walkable(){
                        self.walkable[y as usize][x as usize] = false;
                        break;
                    }
                }
            }
        }
    }
    pub fn is_inside(&self, point : Point) -> bool{
        point.x >= 0 && point.x < self.width as i32 && point.y >= 0 && point.y < self.height as i32
    }
    pub fn is_walkable(&self, point : Point) -> bool{
        self.is_inside(point) && self.walkable[point.y as usize][point.x as usize]
    }
}

pub struct Bot{
    rng : rand::prelude::ThreadRng,
    walkable : Walkable
}

fn bfs(map : &Walkable, start : Point, end : Point) -> Vec<Point>{
    if(start == end){
        return vec![start];
    }

    let mut queue = Vec::new();
    let mut visited = vec![vec![false; map.width as usize]; map.height as usize];
    let mut parent = vec![vec![Point{x:0, y:0}; map.width as usize]; map.height as usize];
    queue.push(start);
    visited[start.y as usize][start.x as usize] = true;
    while !queue.is_empty(){
        let current = queue.remove(0);
        if current == end{
            break;
        }
        for dir in vec![Point{x:1, y:0}, Point{x:-1, y:0}, Point{x:0, y:1}, Point{x:0, y:-1}]{
            let next = current + dir;
            if map.is_walkable(next) && !visited[next.y as usize][next.x as usize]{
                visited[next.y as usize][next.x as usize] = true;
                parent[next.y as usize][next.x as usize] = current;
                queue.push(next);
            }
        }
    }
    let mut path = Vec::new();
    let mut current = end;
    while current != start{
        path.push(current);
        current = parent[current.y as usize][current.x as usize];
    }
    path.reverse();
    path
}

impl Bot{

    pub fn new() -> Bot{
        Bot{rng : rand::thread_rng(), walkable : Walkable::new()}
    }
    pub fn init(&mut self, map : &Map, turn : u32) -> BotClass{
        self.walkable.update(map);
        BotClass::ShooterBot
    }

    pub fn turn(&mut self, world : &World) -> Turn{
        let my_pos = &world.my_bot.position;
        eprintln!("Spawn info {:?}", world.spawn_info);
        let dirs = vec![Point{x:1, y:0}, Point{x:-1, y:0}, Point{x : 0, y : 1}, Point{x : 0, y : -1}];
        let dest = world.spawn_info.spawn_positions[0].position;
        // let next_pos = bfs(&self.walkable, *my_pos, dest)[0];
        let next_pos = *my_pos + *dirs.choose(&mut self.rng).unwrap();
        let move_turn = Option::Some(MoveTurn::new(next_pos));
        // let shoot_turn = Option::Some(ShootTurn::new(dest));
        let shoot_turn = Option::Some(ShootTurn::new(Point{x: 50, y: 59}));
        let ping_turn = Option::Some(PingTurn::new(Point{x: self.rng.gen_range(1..10), y: self.rng.gen_range(1..10)}, self.rng.gen_range(1..6)));
        Turn{
            move_turn,
            shoot_turn,
            ping_turn
        }
    }
}