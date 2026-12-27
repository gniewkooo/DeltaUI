using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Drawing;
using System.Windows.Forms;

internal sealed class MacroRecorder : Form, IMessageFilter {
    readonly Dictionary<Keys,string> map=new Dictionary<Keys,string>();
    readonly HashSet<string> held=new HashSet<string>();
    readonly Stopwatch clock=new Stopwatch();long last;
    readonly Label count=new Label{Dock=DockStyle.Fill,TextAlign=ContentAlignment.MiddleCenter};
    public readonly List<object[]> RecordedEvents=new List<object[]>();
    void Map(Keys k,string name){map[k]=name;}
    public MacroRecorder(int available){
        Limit=available;Text="Nagrywanie makra";StartPosition=FormStartPosition.CenterParent;ClientSize=new Size(410,140);
        for(int i=0;i<26;i++)Map(Keys.A+i,"Key"+(char)('A'+i));
        for(int i=0;i<10;i++)Map(Keys.D0+i,"Digit"+i);
        for(int i=0;i<12;i++)Map(Keys.F1+i,"F"+(i+1));
        foreach(string name in new[]{"Escape","Tab","Space","Enter","Home","End","PageUp","PageDown","Insert","Delete","Scroll","Pause","PrintScreen"})Map((Keys)Enum.Parse(typeof(Keys),name),name=="Scroll"?"ScrollLock":name);
        Map(Keys.Up,"ArrowUp");Map(Keys.Down,"ArrowDown");Map(Keys.Left,"ArrowLeft");Map(Keys.Right,"ArrowRight");Map(Keys.Back,"Backspace");Map(Keys.CapsLock,"CapsLock");Map(Keys.Oem3,"Backquote");Map(Keys.OemMinus,"Minus");Map(Keys.Oemplus,"Equal");Map(Keys.Oem4,"BracketLeft");Map(Keys.Oem6,"BracketRight");Map(Keys.Oem5,"Backslash");Map(Keys.Oem1,"Semicolon");Map(Keys.Oem7,"Quote");Map(Keys.Oemcomma,"Comma");Map(Keys.OemPeriod,"Period");Map(Keys.Oem2,"Slash");Map(Keys.Apps,"Menu");Map(Keys.LWin,"MetaLeft");
        Button stop=new Button{Text="Zakończ nagrywanie",AutoSize=true,Dock=DockStyle.Bottom};stop.Click+=delegate{if(held.Count==0){DialogResult=DialogResult.OK;Close();}else count.Text="Puść nagrywane klawisze przed zakończeniem.";};
        Controls.Add(count);Controls.Add(stop);count.Text="Naciśnij klawisze, potem kliknij Zakończ nagrywanie.";Shown+=delegate{clock.Start();Application.AddMessageFilter(this);};FormClosed+=delegate{Application.RemoveMessageFilter(this);};
    }
    int Limit;
    public bool PreFilterMessage(ref Message m){
        if(Form.ActiveForm!=this || (m.Msg!=256 && m.Msg!=257 && m.Msg!=260 && m.Msg!=261))return false;
        bool down=m.Msg==256||m.Msg==260;Keys vk=(Keys)m.WParam.ToInt32();uint bits=(uint)m.LParam.ToInt64();bool right=(bits&(1u<<24))!=0;string key;
        if(vk==Keys.ShiftKey)key=((bits>>16)&255)==54?"ShiftRight":"ShiftLeft";else if(vk==Keys.ControlKey)key=right?"ControlRight":"ControlLeft";else if(vk==Keys.Menu)key=right?"AltRight":"AltLeft";else if(!map.TryGetValue(vk,out key))return true;
        if(down){if(held.Contains(key)||RecordedEvents.Count+held.Count+2>Limit)return true;held.Add(key);}else if(!held.Remove(key))return true;
        long now=clock.ElapsedMilliseconds;RecordedEvents.Add(new object[]{key,down?"Wciśnij":"Puść",(RecordedEvents.Count==0?0:Math.Min(32767,now-last)).ToString()});last=now;
        count.Text="Zarejestrowano "+RecordedEvents.Count+" / "+Limit+" zdarzeń.";return true;
    }
}

