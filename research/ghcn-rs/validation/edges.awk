BEGIN{FS=","; rad=atan2(0,-1)/180}
NR==1{print; next}
id!=$1{id=$1;n=0}
n<8{
 for(i=1;i<=n;i++){
   a=sin(($4-y[i])*rad/2)^2+cos($4*rad)*cos(y[i]*rad)*sin(($5-x[i])*rad/2)^2
   if(a<=sin(1000/12742000)^2) next
 }
 y[++n]=$4;x[n]=$5;print
}
