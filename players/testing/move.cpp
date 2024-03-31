#include <bits/stdc++.h>
using namespace std;

using data_stream = stringstream;

const string dot = ".";

data_stream get_data(){
    string cur;
    data_stream ret;
    while(getline(cin, cur) && cur != dot)
        ret << cur << "\n";
    return ret;
}

int main(){
    int cur_x = 4, cur_y = 4;
    while(1){
        data_stream data = get_data();
        string type;
        data >> type;
        if(type == "INIT")
            cout << 1 << "\n";
        else{
            cout << "MOVE " << ++cur_x << " " << cur_y << endl;
        }
        cout << dot << endl;
    }
}
