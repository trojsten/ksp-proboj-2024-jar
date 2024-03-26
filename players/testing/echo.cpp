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
    while(1){
        data_stream data = get_data();
        cout << 0 << "\n"
        //<< 0 << "\n"
        //<< 0 << "\n"
        << "." << endl;
        cerr << data.str() << endl;
    }
}