using System;
using System.IO;
using System.Linq;
using System.Text;
using System.Collections.Generic;
using System.Security.Cryptography;
using System.Windows.Forms;

internal static class ProfileFile {
    static IEnumerable<int[]> Sections(int p){
        yield return new[]{2,p,0,0,88};
        for(int layer=1;layer<=2;layer++)yield return new[]{3,p,layer,0,192};
        yield return new[]{4,0,p,0,248};yield return new[]{4,1,p,0,136};
        yield return new[]{9,p,0,0,61};
        for(int pal=1;pal<=5;pal++)for(int half=1;half<=2;half++)yield return new[]{10,p,pal,half,192};
        for(int m=1;m<=10;m++)yield return new[]{5,m,0,0,240};
    }
    static byte[] Get(Keyboard k,int[] s){return s[0]==2?k.Read(s[1]):k.Block(s[0],s[1],s[2],s[3]);}
    static byte[] Digest(byte[] b){using(var sha=SHA256.Create())return sha.ComputeHash(b);}
    static readonly byte[] Magic=Encoding.ASCII.GetBytes("DPS-DELTA-ANSI-01");
    public static void Export(Keyboard k,int p,string path){
        using(var stream=new MemoryStream()){
            stream.Write(Magic,0,Magic.Length);
            foreach(var s in Sections(p))stream.Write(Get(k,s),8,s[4]);
            byte[] data=stream.ToArray(),bytes=data.Concat(Digest(data)).ToArray();
            string tmp=path+"."+Guid.NewGuid().ToString("N")+".tmp";
            try{File.WriteAllBytes(tmp,bytes);if(File.Exists(path))File.Replace(tmp,path,null);else File.Move(tmp,path);}
            finally{if(File.Exists(tmp))File.Delete(tmp);}
        }
    }
    public static void Import(Keyboard k,int p,string path){
        k.CheckActive(p);
        int size=Magic.Length+Sections(p).Sum(s=>s[4]);if(new FileInfo(path).Length!=size+32)throw new IOException("Niepoprawny rozmiar kopii.");
        byte[] file=File.ReadAllBytes(path);
        if(!Magic.SequenceEqual(file.Take(Magic.Length))||!Digest(file.Take(size).ToArray()).SequenceEqual(file.Skip(size)))throw new IOException("Plik uszkodzony lub niezgodny.");
        var sections=Sections(p).ToList();var old=sections.Select(s=>Get(k,s)).ToArray();var next=old.Select(b=>(byte[])b.Clone()).ToArray();
        int at=Magic.Length;for(int i=0;i<sections.Count;i++){int count=sections[i][4];Array.Copy(file,at,next[i],8,count);at+=count;}
        byte[] config=next[0];if(config[8]<1||config[8]>4||config[9]>14||config[88]>3)throw new IOException("Nieobsługiwane wartości profilu.");
        for(int n=1;n<=sections.Count;n++){
            int i=n%sections.Count;int[] s=sections[i];byte[] b=next[i];if(b.SequenceEqual(old[i]))continue;
            try {
                if(s[0]==2){if(!k.Read(p).SequenceEqual(old[i]))throw new IOException("Profil zmienił się.");k.Write(b);if(!k.Read(p).Skip(8).Take(s[4]).SequenceEqual(b.Skip(8).Take(s[4])))throw new IOException("Brak potwierdzenia zapisu.");}
                else if(s[0]==9)k.Snap(p,old[i],b,b[8]!=0);
                else k.Commit(s[0],s[1],s[2],s[3],old[i],b,s[4]);
            }catch(Exception e){throw new IOException("Przerwano import na sekcji "+(i+1)+". Wcześniejsze sekcje mogły zostać zapisane. Możesz powtórzyć import. "+e.Message);}
        }
    }
    public static void Choose(Keyboard k,int p,bool export){
        using(FileDialog dialog=export?(FileDialog)new SaveFileDialog():new OpenFileDialog()){
            dialog.Filter="Profil Dark Project (*.delta)|*.delta";dialog.DefaultExt="delta";if(export)dialog.FileName="Delta-profil-"+p+".delta";
            if(dialog.ShowDialog()!=DialogResult.OK)return;
            if(export)Export(k,p,dialog.FileName);
            else if(MessageBox.Show("Wczytać kopię do profilu "+p+"? Zapis obejmuje też 10 slotów makr wspólnych dla wszystkich profili.","Import profilu",MessageBoxButtons.YesNo,MessageBoxIcon.Question)==DialogResult.Yes)Import(k,p,dialog.FileName);
        }
    }
}
