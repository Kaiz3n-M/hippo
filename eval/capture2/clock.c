// for this test only: the wall clock a program sees starts at the time in the file $FAKE_CLOCK (seconds); monotonic clocks are left alone
#include <time.h>
#include <sys/time.h>
#include <stdio.h>
#include <stdlib.h>
static time_t fake(void){ const char*p=getenv("FAKE_CLOCK"); if(!p) return 0; FILE*f=fopen(p,"r"); if(!f) return 0; long t=0; if(fscanf(f,"%ld",&t)!=1) t=0; fclose(f); return t; }
int my_cg(clockid_t c, struct timespec*ts){ int r=clock_gettime(c,ts); if(!r&&c==CLOCK_REALTIME){ time_t t=fake(); if(t) ts->tv_sec=t; } return r; }
int my_gtod(struct timeval*tv, void*z){ int r=gettimeofday(tv,z); if(!r&&tv){ time_t t=fake(); if(t) tv->tv_sec=t; } return r; }
#define I(n,o) __attribute__((used)) static struct{const void*a;const void*b;} _i_##o __attribute__((section("__DATA,__interpose")))={(const void*)(unsigned long)&n,(const void*)(unsigned long)&o};
I(my_cg,clock_gettime) I(my_gtod,gettimeofday)
