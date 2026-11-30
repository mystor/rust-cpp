#ifndef headers_outer_h__
#define headers_outer_h__

#include "inner.h"

inline int outer_value() { return inner_value() + 1; }

#endif // defined(headers_outer_h__)
