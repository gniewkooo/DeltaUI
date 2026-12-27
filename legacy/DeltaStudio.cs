using System;
using System.IO;
using System.Linq;
using System.Text;
using System.Drawing;
using System.Threading;
using System.ComponentModel;
using System.Windows.Forms;
using Microsoft.Win32.SafeHandles;
using System.Runtime.InteropServices;
using System.Collections.Generic;

internal sealed class Keyboard : IDisposable
{
    [DllImport("hid.dll")] static extern void HidD_GetHidGuid(out Guid guid);
    [DllImport("cfgmgr32.dll", CharSet=CharSet.Unicode)] static extern uint CM_Get_Device_Interface_List_SizeW(out uint n,ref Guid g,string id,uint flags);
    [DllImport("cfgmgr32.dll", CharSet=CharSet.Unicode)] static extern uint CM_Get_Device_Interface_ListW(ref Guid g,string id,[Out] char[] paths,uint n,uint flags);
    [DllImport("kernel32.dll", CharSet=CharSet.Unicode,SetLastError=true)] static extern SafeFileHandle CreateFile(string path,uint access,uint share,IntPtr security,uint mode,uint attrs,IntPtr template);
    [DllImport("hid.dll")] static extern bool HidD_GetProductString(SafeFileHandle h,byte[] buf,int size);
    [DllImport("hid.dll")] static extern bool HidD_GetPreparsedData(SafeFileHandle h,out IntPtr data);
    [DllImport("hid.dll")] static extern bool HidD_FreePreparsedData(IntPtr data);
    [DllImport("hid.dll")] static extern int HidP_GetCaps(IntPtr data,[Out] ushort[] caps);
    [DllImport("hid.dll",SetLastError=true)] static extern bool HidD_SetFeature(SafeFileHandle h,byte[] b,int n);
    [DllImport("hid.dll",SetLastError=true)] static extern bool HidD_GetFeature(SafeFileHandle h,[In,Out] byte[] b,int n);
    SafeFileHandle handle;
    Keyboard(SafeFileHandle h){handle=h;}
    public void Dispose(){handle.Dispose();}
    public static Keyboard Open(){
        Guid g; HidD_GetHidGuid(out g);
        uint size;
        if(CM_Get_Device_Interface_List_SizeW(out size,ref g,null,0)!=0) throw new IOException("Windows nie zwrócił listy urządzeń HID.");
        char[] paths=new char[size];
        if(CM_Get_Device_Interface_ListW(ref g,null,paths,size,0)!=0) throw new IOException("Lista urządzeń zmieniła się. Ponów odczyt.");
        List<Keyboard> found=new List<Keyboard>();
        foreach(string path in new string(paths).Split('\0')){
            string id=path.ToLowerInvariant();
            if(!id.Contains("vid_342d&pid_e40f")) continue;
            SafeFileHandle h=CreateFile(path,0xC0000000,3,IntPtr.Zero,3,0,IntPtr.Zero);
            bool keep=false;
            try {
                byte[] name=new byte[252]; IntPtr data;
                if(h.IsInvalid || !HidD_GetProductString(h,name,name.Length)) continue;
                string product=Encoding.Unicode.GetString(name).TrimEnd('\0');
                if(!product.StartsWith("DPKB_DELTA_87",StringComparison.OrdinalIgnoreCase) || !product.EndsWith("ANSI",StringComparison.OrdinalIgnoreCase)) continue;
                if(!HidD_GetPreparsedData(h,out data)) continue;
                ushort[] caps=new ushort[32];
                try {if(HidP_GetCaps(data,caps)!=0x110000 || caps[0]!=1 || caps[1]!=0xff01 || caps[4]!=256) continue;}
                finally {HidD_FreePreparsedData(data);}
                found.Add(new Keyboard(h)); keep=true;
            } finally {if(!keep) h.Dispose();}
        }
        if(found.Count==1) return found[0];
        foreach(Keyboard k in found) k.Dispose();
        throw new IOException(found.Count==0 ? "Nie znaleziono zgodnego interfejsu Delty. Podłącz klawiaturę przez USB, zamknij Web Lab i kliknij Odczytaj." : "Podłącz tylko jedną Deltę i ponów odczyt.");
    }
    void Send(byte[] packet){if(!HidD_SetFeature(handle,packet,256)) throw new Win32Exception();}
    public byte[] Read(int profile){
        byte[] request=new byte[256]; request[0]=7; request[1]=0x82; request[2]=(byte)profile; Send(request);
        Thread.Sleep(35);
        byte[] b=new byte[256]; b[0]=7;
        if(!HidD_GetFeature(handle,b,256)) throw new Win32Exception();
        if(b[0]!=7 || (b[1]!=2 && b[1]!=0x82) || b[2]!=profile || b[8]<1 || b[8]>4 || b[9]>14 || (b[9]<14 && b[10+b[9]]>4) || b[88]>3)
            throw new InvalidDataException("Układ odpowiedzi profilu różni się od obsługiwanego. Zapis zablokowany.");
        return b;
    }
    public byte[] Block(int op,int a,int b,int c){
        byte[] request=new byte[256];request[0]=7;request[1]=(byte)(128+op);request[2]=(byte)a;request[3]=(byte)b;request[4]=(byte)c;
        Send(request);Thread.Sleep(35);byte[] result=new byte[256];result[0]=7;
        if(!HidD_GetFeature(handle,result,256))throw new Win32Exception();
        if(result[0]!=7 || result[1]!=request[1] || result[2]!=a || result[3]!=b || result[4]!=c)throw new IOException("Nieoczekiwana odpowiedź USB.");
        return result;
    }
    public void Commit(int op,int a,int b,int c,byte[] before,byte[] after,int count){
        byte[] live=Block(op,a,b,c);
        if(!before.Skip(8).Take(count).SequenceEqual(live.Skip(8).Take(count)))throw new IOException("Dane zmieniły się. Odczytaj je ponownie.");
        if(after.Skip(8).Take(count).SequenceEqual(live.Skip(8).Take(count)))return;
        byte[] output=(byte[])live.Clone();output[1]=(byte)op;if(op==10)Array.Clear(output,5,3);Array.Copy(after,8,output,8,count);Send(output);Thread.Sleep(110);
        if(!after.Skip(8).Take(count).SequenceEqual(Block(op,a,b,c).Skip(8).Take(count)))throw new IOException("Odczyt nie potwierdził zapisu.");
    }
    public void WritePalette(int profile,int slot,byte[] oldRG,byte[] oldB,byte[] rg,byte[] blue,byte[] config){
        if(config[2]!=profile) throw new IOException("Profil i paleta muszą mieć ten sam numer profilu.");
        byte[][] before={oldRG,oldB}, after={rg,blue};
        for(int i=0;i<2;i++)if(!Block(10,profile,slot,i+1).Skip(8).Take(192).SequenceEqual(before[i].Skip(8).Take(192)))throw new IOException("Paleta zmieniła się od odczytu.");
        Write(config);
        for(int i=0;i<2;i++){
            byte[] packet=new byte[256];packet[0]=7;packet[1]=10;packet[2]=(byte)profile;packet[3]=(byte)slot;packet[4]=(byte)(i+1);
            Array.Copy(after[i],8,packet,8,192);Send(packet);Thread.Sleep(35);
        }
        Thread.Sleep(180);
        for(int i=0;i<2;i++)if(!Block(10,profile,slot,i+1).Skip(8).Take(192).SequenceEqual(after[i].Skip(8).Take(192)))throw new IOException("Klawiatura nie potwierdziła palety RGB.");
    }
    public void Snap(int profile,byte[] before,byte[] after,bool enabled){
        byte[] live=Block(9,profile,0,0);
        if(!live.Skip(8).Take(61).SequenceEqual(before.Skip(8).Take(61)))throw new IOException("Odczytaj grupy ponownie.");
        byte[] packet=new byte[256];packet[0]=7;packet[1]=9;packet[2]=(byte)profile;packet[3]=(byte)(enabled?1:0);
        Array.Copy(after,9,packet,8,60);Send(packet);Thread.Sleep(110);
        byte[] check=Block(9,profile,0,0);if(check[8]!=packet[3])throw new IOException("Nie potwierdzono zmiany Snap Tap.");
        for(int i=0;i<60;i+=3){if(check[10+i]!=after[10+i] || (after[10+i]!=0 && (check[9+i]!=after[9+i] || check[11+i]!=after[11+i])))throw new IOException("Nie potwierdzono grup Snap Tap.");if(after[10+i]==0)break;}
    }
    public void CheckActive(int profile)
    {
        if (ActiveProfile() != profile)
            throw new IOException("Przed zapisem aktywuj profil " + profile + " w ustawieniach profilu.");
    }

    public void Write(byte[] data)
    {
        // The firmware applies command 0x02 to the active profile even when the packet names a different one.
        CheckActive(data[2]);
        byte[] packet = (byte[])data.Clone();
        packet[1] = 2;
        Send(packet);
        Thread.Sleep(120);
    }
    public int ActiveProfile(){
        byte[] b=new byte[256];b[0]=7;b[1]=129;Send(b);Thread.Sleep(60);Array.Clear(b,1,255);
        if(!HidD_GetFeature(handle,b,256))throw new Win32Exception();
        if(b[1]!=129||b[2]<1||b[2]>3)throw new IOException("Nie rozpoznano aktywnego profilu.");return b[2];
    }
    public void ShowProfile(int p){if(ActiveProfile()!=p){Activate(p);Thread.Sleep(150);if(ActiveProfile()!=p)throw new IOException("Klawiatura nie potwierdziła zmiany profilu.");}}
    public void Activate(int p){byte[] b=new byte[256]; b[0]=7;b[1]=1;b[2]=(byte)p;Send(b);}
}

internal partial class Editor : Form {
    ComboBox profile=List("1","2","3"), effect=List("Fala","Cykl kolorów","Losowy","Oddychanie","Ślad","Stały kolor","Spirala","Gwiazda","Rzeka","Kręgi","Reakcja","Rozbłysk","Sinusoida","Deszcz","Własny układ RGB"),
        bright=List("0%","25%","50%","75%","100%"),speed=List("100%","75%","50%","25%","0%"),poll=List("125 Hz","250 Hz","500 Hz","1000 Hz"), debounce=List("0 ms","2 ms","8 ms","12 ms");
    Button color=new Button(),read=new Button(),save=new Button(),activate=new Button();
    Label status=new Label(); CheckBox multi=new CheckBox(); byte[] snapshot;
    static ComboBox List(params string[] values){ComboBox c=new StudioSelect();c.DropDownStyle=ComboBoxStyle.DropDownList;c.Items.AddRange(values);return c;}
    TableLayoutPanel table=new TableLayoutPanel();
    void Row(string label,Control c){int r=table.RowCount++;table.Controls.Add(new Label{Text=label,AutoSize=true,Anchor=AnchorStyles.Left},0,r);c.Dock=DockStyle.Fill;table.Controls.Add(c,1,r);}
    void EnableEditing(bool enabled){foreach(Control c in new Control[]{effect,bright,speed,poll,debounce,color,multi,save,activate}) c.Enabled=enabled;}
    public Editor(){BuildStudio();} 
    int Profile{get{return profile.SelectedIndex+1;}}
    void InvalidateProfile(){snapshot=null;EnableEditing(false);}
    void Run(Action a){try{UseWaitCursor=true;a();}catch(Exception ex){InvalidateProfile();status.Text=ex.Message;}finally{UseWaitCursor=false;}}
    void SetColor(Color c){color.BackColor=c;color.ForeColor=c.GetBrightness()>0.5?Color.Black:Color.White;color.Text=ColorTranslator.ToHtml(c);}
    void ShowEffect(){int e=effect.SelectedIndex;if(e<0)return;int br=snapshot[10+e],sp=snapshot[24+e];bright.SelectedIndex=br<=4?br:-1;speed.SelectedIndex=sp>=1&&sp<=5?sp-1:-1;multi.Checked=snapshot[38+e]==8;multi.Enabled=snapshot[38+e]==0||snapshot[38+e]==8;color.Enabled=new[]{3,4,5,8,9,10,11,12,13}.Contains(e);bright.Enabled=speed.Enabled=multi.Enabled=e<14;}
    void LoadData(byte[] b){snapshot=b;EnableEditing(true);effect.SelectedIndex=b[9];ShowEffect();poll.SelectedIndex=b[8]-1;debounce.SelectedIndex=b[88];SetColor(Color.FromArgb(b[59],b[67],b[75]));}
    void Read(){using(Keyboard k=Keyboard.Open()){LoadData(k.Read(Profile));}status.Text="Odczytano profil "+Profile+"."; }
    void Save(){
        using(Keyboard k=Keyboard.Open()){
            byte[] current=k.Read(Profile);
            if(!current.SequenceEqual(snapshot))throw new IOException("Profil zmienił się od odczytu. Odczytaj go ponownie.");
            byte[] b=(byte[])current.Clone();int e=effect.SelectedIndex;b[9]=(byte)e;
            if(e<14 && bright.SelectedIndex>=0)b[10+e]=(byte)bright.SelectedIndex;
            if(e<14 && speed.SelectedIndex>=0)b[24+e]=(byte)(speed.SelectedIndex+1);
            if(multi.Enabled)b[38+e]=(byte)(multi.Checked?8:0);
            b[8]=(byte)(poll.SelectedIndex+1);b[88]=(byte)debounce.SelectedIndex;
            if(e==14 && (b[53]<1 || b[53]>5)) b[53]=1; if(e!=14)b[53]=0; if(color.Enabled){b[59]=color.BackColor.R;b[67]=color.BackColor.G;b[75]=color.BackColor.B;}
            if(b.SequenceEqual(current)){status.Text="Brak zmian do zapisania.";return;}
            k.Write(b);byte[] check=k.Read(Profile);
            for(int i=2;i<b.Length;i++)if(b[i]!=current[i]&&check[i]!=b[i])throw new IOException("Ponowny odczyt nie potwierdził wszystkich zmian. Odczytaj profil.");
            LoadData(check);status.Text="Profil "+Profile+" zapisany i odczytany ponownie.";
        }
    }
    [STAThread] static void Main(){Application.EnableVisualStyles();Application.SetCompatibleTextRenderingDefault(false);Application.Run(new Editor());}
}
