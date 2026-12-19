#include <algorithm>
#include <cmath>
#include <vector>
using namespace std;
extern "C" void render(int n,float*tris,unsigned char*out,int N,float angle){
 vector<float> depth(N*N,-1000);
 float c=cos(angle),s=sin(angle);
 for(int k=0;k<n;k++,tris+=12){
 float x[3],y[3],z[3];
 for(int j=0;j<3;j++){
 float X=tris[3*j],Y=tris[3*j+1],Z=tris[3*j+2];
 float a=c*X-s*Y,b=s*X+c*Y;
 x[j]=(0.5+a*.209)*N; y[j]=(.72+(.615*b-.789*Z)*.209)*N; z[j]=(.789*b+.615*Z)*.209*N;
 }
 float ux=x[1]-x[0],uy=y[1]-y[0],uz=z[1]-z[0],vx=x[2]-x[0],vy=y[2]-y[0],vz=z[2]-z[0],d=ux*vy-uy*vx;
 if(abs(d)<.0001) continue;
 float nx=uy*vz-uz*vy,ny=uz*vx-ux*vz,nz=d;
 float l=copysignf(1.f,d)/sqrtf(nx*nx+ny*ny+nz*nz);
 nx*=l;ny*=l;nz*=l;
 float key=max(0.f,-nx*.54f-ny*.72f+nz*.44f);
 float rim=max(0.f,nx*.8f-ny*.48f-nz*.33f);
 float shade=.59f+.57f*key+.26f*rim;
 int rgb[3];for(int i=0;i<3;i++)rgb[i]=clamp(int(255*tris[9+i]*shade+rim*(12+12*i)+key*key*10),0,255);
 for(int b=max(0,(int)min({y[0],y[1],y[2]}));b<=min(N-1,(int)max({y[0],y[1],y[2]}));b++)
 for(int a=max(0,(int)min({x[0],x[1],x[2]}));a<=min(N-1,(int)max({x[0],x[1],x[2]}));a++){
 float dx=a+.5-x[0],dy=b+.5-y[0],u=(dx*vy-dy*vx)/d,v=(dy*ux-dx*uy)/d;
 if(u<0||v<0||u+v>1)continue;
 int i=b*N+a;float h=z[0]+uz*u+vz*v;
 if(h>depth[i]){depth[i]=h;for(int j=0;j<3;j++)out[i*4+j]=rgb[j];out[i*4+3]=255;}
 }
 }
}
