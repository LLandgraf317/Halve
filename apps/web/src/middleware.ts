import { NextResponse, type NextRequest } from "next/server";
import createMiddleware from "next-intl/middleware";
import { createServerClient } from "@supabase/ssr";
import { routing } from "@/i18n/routing";

const intl = createMiddleware(routing);

const PUBLIC_PATHS = [/^\/(en|ko|de|es)?\/?login$/, /^\/(en|ko|de|es)?\/?signup$/, /^\/$/];

export async function middleware(req: NextRequest) {
  // 1) Locale routing
  const intlResponse = intl(req);

  // 2) Refresh Supabase session cookies on every request so SSR sees a fresh token.
  const response = intlResponse ?? NextResponse.next();
  const supabase = createServerClient(
    process.env.NEXT_PUBLIC_SUPABASE_URL!,
    process.env.NEXT_PUBLIC_SUPABASE_ANON_KEY!,
    {
      cookies: {
        getAll: () => req.cookies.getAll(),
        setAll: (cookies) => {
          cookies.forEach(({ name, value, options }) =>
            response.cookies.set(name, value, options),
          );
        },
      },
    },
  );
  const { data: { user } } = await supabase.auth.getUser();

  // 3) Gate everything except public paths
  const path = req.nextUrl.pathname;
  const isPublic = PUBLIC_PATHS.some((re) => re.test(path));
  if (!user && !isPublic) {
    const url = req.nextUrl.clone();
    url.pathname = "/login";
    return NextResponse.redirect(url);
  }

  return response;
}

export const config = {
  // Skip Next.js internals and static files
  matcher: ["/((?!_next|_vercel|.*\\..*).*)"],
};
