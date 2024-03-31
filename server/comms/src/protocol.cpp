#include "protocol.h"

using namespace std;
using namespace runner;

data_stream runner::read(Status &s){
    string status;
    getline(cin, status);
    #ifdef D_COMMS
    cerr << "STATUS: " << status << endl;
    #endif
    if(status == "OK"){
        s = Status::Ok;
    }else if(status == "DIED"){
        s = Status::Died;
    }else{
        s = Status::Error;
    }

    data_stream out;
    string tmp;
    while(getline(cin, tmp) && tmp != dot){
        out << tmp << "\n";
        #ifdef D_COMMS
        cerr << "DATA: " << tmp << endl;
        #endif
    }
    #ifdef D_COMMS
    cerr << "ALL DATA: " << out.str() << endl;
    #endif

    return out;
}

void runner::sendCommand(const string command){
    cout << command << "\n" << dot << endl << flush;
}

void runner::sendCommand(const string command, const string &payload){
    cout << command << "\n" << payload << "\n" << dot << endl << flush;
}

void runner::sendCommand(const string command,const vector<string> &args, const string &payload){
    cout << command;
    #ifdef D_COMMS
    cerr << command;
    #endif
    for(string s : args){
        cout << " " << s;
        #ifdef D_COMMS
        cerr << " " << s;
        #endif
    }
    cout << "\n";
    #ifdef D_COMMS
    cerr << "\n";
    #endif
    if(payload != ""){
        cout << payload;
        #ifdef D_COMMS
        cerr << payload;
        #endif
    }
    cout << dot << endl << flush;
    #ifdef D_COMMS
    cerr << dot << endl;
    #endif
}
