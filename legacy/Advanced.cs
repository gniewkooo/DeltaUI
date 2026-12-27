using System;
using System.IO;
using System.Linq;
using System.Drawing;
using System.Collections.Generic;
using System.Windows.Forms;

internal sealed partial class Advanced : Form {
    readonly Keyboard keyboard;readonly int profile;
    readonly ComboBox page=new StudioSelect(), slot=new StudioSelect();
    readonly DataGridView grid=new DataGridView();
    readonly CheckBox enabled=new CheckBox{Text="Snap Tap włączony",AutoSize=true};
    readonly Label message=new Label{AutoSize=true,Padding=new Padding(8)};
    readonly Dictionary<string,int> actions=new Dictionary<string,int>();
    readonly Dictionary<string,int> keys=new Dictionary<string,int>();
    byte[] original,second,repeat0,repeat1;
    Button save;
    int Tab{get{return page.SelectedIndex;}} int Slot{get{return slot.SelectedIndex+1;}}
    static Button Btn(string name, Action action){Button b=new Button{Text=name,AutoSize=true};b.Click+=delegate{action();};return b;}
    public Advanced(Keyboard k,int p){
        keyboard=k;profile=p;Text=Theme.ProductName+"  /  Profil "+p;Size=new Size(780,600);MinimumSize=new Size(640,420);Font=new Font("Segoe UI",10);StartPosition=FormStartPosition.CenterParent;
        for(int i=0;i<96;i++)if(Matrix.Codes[i]!=0 && Matrix.Names[i]!="" && Matrix.Names[i]!="K64") keys[Matrix.Names[i]]=Matrix.Codes[i];
        foreach(var pair in keys)actions[pair.Key]=256+pair.Value;
        actions["Fn"]=6*256;actions["Wyłącz klawisz"]=0;
        string[] media={"Odtwarzacz","Odtwórz / pauza","","Głośniej","Ciszej","Stop","Poprzedni","Następny","Strona startowa"};
        for(int i=0;i<media.Length;i++)if(media[i]!="")actions[media[i]]=768+i;
        actions["Kalkulator"]=784;actions["Eksplorator"]=783;actions["Poczta"]=785;
        string[] mouse={"LPM","PPM","Środkowy przycisk","Wstecz","Dalej","Przewiń w górę","Przewiń w dół"};
        for(int i=0;i<mouse.Length;i++)actions[mouse[i]]=9*256+i+1;
        actions["Następny profil"]=8*256;actions["Poprzedni profil"]=8*256+4;
        foreach(var pair in keys)for(int mask=1;mask<16;mask++){
            string label=((mask&1)>0?"Ctrl + ":"")+((mask&2)>0?"Shift + ":"")+((mask&4)>0?"Alt + ":"")+((mask&8)>0?"Win + ":"")+pair.Key;
            actions[label]=((224+mask)<<8)+pair.Value;
        }
        for(int i=1;i<=10;i++)actions["Makro "+i]=5*256+i;
        page.DropDownStyle=slot.DropDownStyle=ComboBoxStyle.DropDownList;page.Width=230;slot.Width=140;
        page.Items.AddRange(new[]{"Przypisania klawiszy","Makra","Snap Tap","Kolory klawiszy"});
        FlowLayoutPanel bar=new FlowLayoutPanel{Dock=DockStyle.Top,AutoSize=true,Padding=new Padding(5)};
        bar.Controls.AddRange(new Control[]{page,slot,enabled,Btn("Odczytaj",LoadSafe)});
        FlowLayoutPanel foot=new FlowLayoutPanel{Dock=DockStyle.Bottom,AutoSize=true,Padding=new Padding(5)};
        save=Btn("Zapisz",delegate{Try(delegate{grid.EndEdit();Store();LoadPage();checkpoint=State();message.Text="Zapis potwierdzony odczytem.";});});foot.Controls.Add(save);foot.Controls.Add(message);
        grid.Dock=DockStyle.Fill;grid.AutoSizeColumnsMode=DataGridViewAutoSizeColumnsMode.Fill;grid.RowHeadersWidth=32;grid.BackgroundColor=SystemColors.Window;grid.AllowUserToOrderColumns=false;
        Controls.Add(grid);Controls.Add(bar);Controls.Add(foot);
        page.SelectedIndexChanged+=delegate{slot.Items.Clear();int n=Tab==0?2:Tab==1?10:Tab==2?1:5;for(int i=1;i<=n;i++)slot.Items.Add(Tab==0?(i==1?"Podstawowa":"Warstwa Fn"):Tab==1?"Makro "+i:Tab==3?"Paleta "+i:"Grupy");enabled.Visible=Tab==2;slot.SelectedIndex=0;};
        int previousSlot=-1;bool restoring=false;
        slot.SelectedIndexChanged+=delegate{if(restoring||Slot==0)return;if(Visible&&previousSlot>=0&&!CanLeave()){restoring=true;slot.SelectedIndex=previousSlot;restoring=false;return;}previousSlot=slot.SelectedIndex;LoadSafe();};
        grid.CellDoubleClick+=delegate(object o,DataGridViewCellEventArgs e){if(Tab!=3||e.RowIndex<0||e.ColumnIndex!=1)return;using(ColorDialog d=new ColorDialog{FullOpen=true,Color=ParseColor(grid.Rows[e.RowIndex].Cells[1].Value)})if(d.ShowDialog()==DialogResult.OK)grid.Rows[e.RowIndex].Cells[1].Value=Html(d.Color);};
        Button record=Btn("Nagraj sekwencję",delegate{Try(delegate{
            int free=80-grid.Rows.Cast<DataGridViewRow>().Count(r=>!r.IsNewRow);
            if(free<2)throw new FormatException("Brak miejsca na kolejne zdarzenia.");
            using(var recorder=new MacroRecorder(free))if(recorder.ShowDialog(this)==DialogResult.OK)foreach(var row in recorder.RecordedEvents)grid.Rows.Add(row);
        });});bar.Controls.Add(record);page.SelectedIndexChanged+=delegate{record.Visible=Tab==1;};page.SelectedIndex=0;
    }
    void Try(Action a){try{a();}catch(Exception e){message.Text=e.Message;}}
    void LoadSafe(){save.Enabled=false;Try(LoadPage);if(save.Enabled)checkpoint=State();}
    void TextCol(string name,bool ro){grid.Columns.Add(new DataGridViewTextBoxColumn{HeaderText=name,ReadOnly=ro,SortMode=DataGridViewColumnSortMode.NotSortable});}
    DataGridViewComboBoxColumn Choices(string name,IEnumerable<string> options){
        var c=new DataGridViewComboBoxColumn{HeaderText=name,FlatStyle=FlatStyle.Flat};c.Items.AddRange(options.Cast<object>().ToArray());grid.Columns.Add(c);return c;
    }
    static string Html(Color c){return String.Format("#{0:X2}{1:X2}{2:X2}",c.R,c.G,c.B);}
    static Color ParseColor(object v){string s=Convert.ToString(v);if(s.Length!=7||s[0]!='#')throw new FormatException("Podaj kolor jako #RRGGBB.");return Color.FromArgb(255,Color.FromArgb(Convert.ToInt32(s.Substring(1),16)));}
    static string Lookup(Dictionary<string,int> d,int n){foreach(var p in d)if(p.Value==n)return p.Key;return "Kod "+n;}
    static int Decode(Dictionary<string,int> d,object v){int result;string s=Convert.ToString(v);if(d.TryGetValue(s,out result))return result;if(s.StartsWith("Kod ") && int.TryParse(s.Substring(4),out result))return result;throw new FormatException("Uzupełnij wszystkie pola wiersza.");}
    static void Include(DataGridViewComboBoxColumn c,string s){if(!c.Items.Contains(s))c.Items.Add(s);}
    void LoadPage(){
        grid.Rows.Clear();grid.Columns.Clear();grid.AllowUserToAddRows=grid.AllowUserToDeleteRows=Tab==1||Tab==2;
        if(Tab==0){
            repeat0=keyboard.Block(4,0,profile,0);repeat1=keyboard.Block(4,1,profile,0);original=keyboard.Block(3,profile,Slot,0);TextCol("Klawisz",true);var col=Choices("Funkcja",actions.Keys);TextCol("Makro: powtórzenia¹",false);
            for(int i=0;i<96;i++)if(Matrix.Names[i]!="" && Matrix.Names[i]!="K64"){
                int code=original[104+i]*256+original[8+i];string name=Lookup(actions,code);Include(col,name);int j=(Slot-1)*192+i*2;byte[] repeats=j<248?repeat0:repeat1;j=8+j%248;
                string times=(code>>8)==5?(repeats[j]==255?"przełącz":repeats[j+1].ToString()):"";
                grid.Rows[grid.Rows.Add(Matrix.Names[i],name,times)].Tag=i;
            }
        }else if(Tab==1){
            original=keyboard.Block(5,Slot,0,0);var col=Choices("Klawisz",keys.Keys);Choices("Zdarzenie",new[]{"Wciśnij","Puść"});TextCol("Opóźnienie (ms)",false);
            for(int i=0;i<80;i++){int j=8+i*3;if(original[j+2]==0)break;string n=Lookup(keys,original[j+2]);Include(col,n);grid.Rows.Add(n,original[j]>=128?"Wciśnij":"Puść",((original[j]&127)*256+original[j+1]).ToString());}
        }else if(Tab==2){
            original=keyboard.Block(9,profile,0,0);enabled.Checked=original[8]!=0;var a=Choices("Klawisz 1",keys.Keys);var b=Choices("Klawisz 2",keys.Keys);Choices("Priorytet",Modes);
            for(int i=0;i<20;i++){int j=9+3*i;if(original[j+1]==0)break;if(original[j]>3)throw new IOException("Nieznany tryb Snap Tap.");string n=Lookup(keys,original[j+1]),m=Lookup(keys,original[j+2]);Include(a,n);Include(b,m);grid.Rows.Add(n,m,Modes[original[j]]);}
        }else{
            original=keyboard.Block(10,profile,Slot,1);second=keyboard.Block(10,profile,Slot,2);TextCol("Klawisz",true);TextCol("RGB  •  dwuklik otwiera paletę",false);
            for(int i=0;i<96;i++)if(Matrix.Names[i]!=""&&Matrix.Names[i]!="K64")grid.Rows[grid.Rows.Add(Matrix.Names[i],Html(Color.FromArgb(original[8+i],original[104+i],second[8+i])))].Tag=i;
        }
        grid.ClearSelection();save.Enabled=true;message.Text=Tab==1?"Slot makra jest wspólny dla profili.":Tab==3?"Zapis palety również wybiera ją jako efekt profilu.":Tab==0?"¹ 1–255 razy, 0 do puszczenia, przełącz lub puste (1 raz).":"Odczytano z klawiatury.";
    }
    static string[] Modes={"Ostatni wciśnięty","Pierwszy klawisz","Drugi klawisz","Neutralny"};
    void Store(){
        var rows=grid.Rows.Cast<DataGridViewRow>().Where(r=>!r.IsNewRow).ToList();
        byte[] b=(byte[])original.Clone();
        if(Tab==0){
            foreach(var r in rows){int i=(int)r.Tag,n=Decode(actions,r.Cells[1].Value);b[8+i]=(byte)n;b[104+i]=(byte)(n>>8);}
            byte[] first=(byte[])repeat0.Clone(),last=(byte[])repeat1.Clone();
            foreach(var r in rows){int i=(int)r.Tag;if(b[104+i]!=5)continue;string val=Convert.ToString(r.Cells[2].Value).Trim();int times=1;
                if(val!="" && val!="przełącz" && (!int.TryParse(val,out times)||times<0||times>255))throw new FormatException("Podaj liczbę 0–255 lub przełącz.");
                int j=(Slot-1)*192+i*2;byte[] part=j<248?first:last;j=8+j%248;part[j]=(byte)(val=="przełącz"?255:0);part[j+1]=(byte)(val=="przełącz"?255:times);}
            keyboard.Commit(4,0,profile,0,repeat0,first,248);keyboard.Commit(4,1,profile,0,repeat1,last,136);
            keyboard.Commit(3,profile,Slot,0,original,b,192);
        }else if(Tab==1){
            if(rows.Count>80)throw new FormatException("Makro mieści do 80 zdarzeń.");Array.Clear(b,8,240);
            for(int i=0;i<rows.Count;i++){var r=rows[i];int code=Decode(keys,r.Cells[0].Value),ms;string direction=Convert.ToString(r.Cells[1].Value);if(!int.TryParse(Convert.ToString(r.Cells[2].Value),out ms)||ms<0||ms>32767|| (direction!="Wciśnij"&&direction!="Puść"))throw new FormatException("Wybierz zdarzenie i opóźnienie 0–32767 ms.");int j=8+3*i;b[j]=(byte)((ms>>8)+(direction=="Wciśnij"?128:0));b[j+1]=(byte)ms;b[j+2]=(byte)code;}
            keyboard.Commit(5,Slot,0,0,original,b,240);
        }else if(Tab==2){
            if(rows.Count>20)throw new FormatException("Maksymalnie 20 grup.");Array.Clear(b,9,60);
            for(int i=0;i<rows.Count;i++){var r=rows[i];int a=Decode(keys,r.Cells[0].Value),c=Decode(keys,r.Cells[1].Value),mode=Array.IndexOf(Modes,Convert.ToString(r.Cells[2].Value));if(mode<0||a==c)throw new FormatException("Wybierz dwa różne klawisze i priorytet.");b[9+3*i]=(byte)mode;b[10+3*i]=(byte)a;b[11+3*i]=(byte)c;}
            keyboard.Snap(profile,original,b,enabled.Checked);
        }else{
            byte[] c=(byte[])second.Clone();foreach(var r in rows){int i=(int)r.Tag;Color color=ParseColor(r.Cells[1].Value);b[8+i]=color.R;b[104+i]=color.G;c[8+i]=color.B;}
            keyboard.Commit(10,profile,Slot,1,original,b,192);keyboard.Commit(10,profile,Slot,2,second,c,192);byte[] settings=keyboard.Read(profile);
            if(settings[9]!=14||settings[53]!=Slot){settings[9]=14;settings[53]=(byte)Slot;keyboard.Write(settings);byte[] check=keyboard.Read(profile);if(check[9]!=14||check[53]!=Slot)throw new IOException("Nie potwierdzono aktywacji palety.");}
        }
    }
}

