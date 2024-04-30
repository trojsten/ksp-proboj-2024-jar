#include "proboj.h"
#include "bot.h"
#include "helper.h"
#include <queue>
#include <unordered_map>
using namespace std;



#define Position Point
#define inf 500
#define BAD -inf
#define PBAD Point(BAD, BAD)
const int bot_width = 3;//todo upravit



template<class A, class B>
ostream& operator<<(ostream& os, const pair<A, B>& p){
    return os << "(" << p.first<<", "<<p.second<<")";
}

template<class A, class B, class C>
basic_ostream<A, B>& operator<< (basic_ostream<A, B>& os, const C& c){
    for(auto it=begin(c); it!= end(c); ++it)
        os<< (it==begin(c)? "":" ")<<*it;
    return os;
}

template<typename... Args>
void dbg(Args&&... args){
    ((cerr<< args<<" |"), ...);
    cerr<<endl;
    cerr<<flush;
}


MyBot myself; Map mapa; 
World divna_cudna_vec;
// TODO nech to vracia enum
BotClass Bot::get_init(const World &world, int turn){
    //vratte classu vasho bota
    if(turn == 0)mapa = world.map;
    // for(auto r : mapa.fields){
    //     for(auto i: r)
    //         cerr<< static_cast<int>(i)<< " ";
    //     cerr<<endl;
    // }
    return BotClass::ShooterBot;
}


/// @brief da sa postavit na poziciu
bool able_to_move(Point pos){
    if(!mapa.is_inside(pos)) return false;

    for(int i = -bot_width/2; i <= bot_width/2;i++){
        for(int j = -bot_width/2; j<= bot_width/2;j++){
            if(mapa.blocks_movement(pos + Point(i, j))) return false;
        }
    }
    return true;
    // for(auto b : world.bots){ //zarata aj teba
    //     Point diff = myself.position - b.position;
    //     if(diff.x < floor(bot_width/2) * 2 || diff.y < floor(bot_width/2) * 2)return false;
    // }

    return true;
}


map<Point, pair<int, Point>> memo;
/// @brief zbehne bfsko z hraca do bodu
/// @return vzdialenost a prvy pohyb alebo `BAD` ak sa dostat neda
pair<int, Point> run_bfs_to_point(Point pos){
    if(memo.find(pos)!= memo.end()){
        return memo[pos];
    }
    queue<pair<Point, pair<int, Point>>> f;
    vector<Point> diff = {{1, 0}, {0, -1}, {-1, 0}, {0, 1}};
    map<Point, bool>bol;
    bol[myself.position];
    for(auto d: diff){
        if(able_to_move(myself.position + d)){
            f.push({myself.position + d, {1, myself.position + d}});
        }
    }
    while(!f.empty()){
        auto t = f.front();f.pop();
        if(bol[t.first]== true)continue;
        bol[t.first] = true;
        if(t.first == pos){
            memo[pos] = t.second;
            return t.second;
        }
        for(auto d:diff){
            if(able_to_move(t.first+d)){
                f.push({t.first+d, {t.second.first + 1, t.second.second}});
            }
        }
    }
    memo[pos] = {BAD, PBAD};
    return {BAD, PBAD};
}
int distance_to_point(Point pos){
    return run_bfs_to_point(pos).first;
}
MoveTurn move_to_point(Point pos){
    auto move = run_bfs_to_point(pos);
    dbg("point", pos, "is at distance", move.first, "with first turn to point", move.second);
    if(move.first){
        return MoveTurn(move.second);
    }
    else return MoveTurn(PBAD);
}

bool blocks_bullets_helper(const Point& p, const Map& m){
    return m.blocks_bullets(p);
    //[&](const Point p, const Map m )->bool{return m.blocks_bullets(p);}
}

Point get_visible_point(OtherBot enemy){
    // dbg("try shooting at enemy at position", enemy.position);
    for(int i = -bot_width/2; i<=bot_width/2;i++){
        for(int j = -bot_width/2; j<=bot_width/2;j++){
            // dbg("i want to shoot at pos", enemy.position+Point(i, j));
            if(ray_cast(myself.position, enemy.position + Point(i, j), mapa,
            blocks_bullets_helper)){
                // dbg("i can shoot at enemy", enemy.team_id, "at position", enemy.position + Point(i, j));
                return enemy.position + Point(i, j);
            }
            // dbg("i cant shoot");
        }
    }
    return PBAD;
}

Point get_shooting_coordinates(const vector<OtherBot>& enemies){
    // dbg("trying to shoot at enemies");
    Point ans = PBAD;
    for(auto b : enemies){
        if(b.team_id == myself.team_id) continue;
        // dbg("found enemy at position", b.position);
        // dbg("checking enemy at", b.position);
        Point t = get_visible_point(b);
        if(t != PBAD){
            if((myself.position - ans).euclidean_dist() > (myself.position - t).euclidean_dist()){ // shooting at closest
                ans = t;
            }
        }
    }
    dbg("shooting at position", ans);
    // if(rand()%3 == 0)return ans + Point(10, 10);
    return ans;
}

// TODO komentare
Turn Bot::get_turn(const World &world, int turn_id){
    memo.clear();
    myself = world.my_bot;
    dbg("starting move at position", myself.position);
    Zone best = world.zones[0]; //chcu ist vsetci na tu istu zonu asi
    for(auto i: world.zones){
        if(distance_to_point(best.center) > distance_to_point(i.center)){
            best = i;
        }
    }
    dbg("moving to zone at position", best.center);
    //spravte turn
    Turn turn;
    // if(world.my_bot_id == 0) turn.move_turn = move_to_point(best.center);
    // else turn.ping_turn = PingTurn(myself.position + Point(+5, +5), 0);
    // if(myself.team_id == 0) 
    //if(world.my_bot_id!=0)
    turn.shoot_turn = ShootTurn(get_shooting_coordinates(world.visible_bots));
    dbg(myself.team_id);
    return turn;
}