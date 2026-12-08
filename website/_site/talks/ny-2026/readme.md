-- title

Neodoc Lightning Talk for the 2026 N.Y. AT Proto Community Day

-- intro

Hey folks, this is a quick intorduction
to Neodoc.

It's from
the perspective of the AT Proto
Atmosphere, but everything
applies to content management
systems and static site generators
as well.

Let's get started. 


-- hr

Neodoc is a plain text format I
created it to manage the content
on my website.

It's specificly designed
to separate content
from its layout. 

The engine was originally embedded
in my statis site generator.
It never felt with extracting it
base on the prominance of markdown.

Then, I learned about the Atmosphere.

-- hr

The Atmosphere is the collection of
apps built with the AT Proto
protoco.

The most prominent of which is
bluesky.

-- hr

The Atmosphere's built on 
Personal Data Servers


-- hr

When you make content in an
app, it gets stored on your
persoanl server. 

Unlike corporate social media
networks that lock down your
content and don't let you
use it anywhere else,

the atmosphere's specifially
designed to let you use
your content in any app you
choose. 

-- hr

The appraoch opens up a world
of possibilities, but comes
with a gotcha in terms of design.


-- hr

If an app saves your content,
embedded in its design,

other apps are stuck using
the same design. 



-- hr

for example,

markdown doesn't have a built-in
way to make spoilers

We can add one with HTML
that works great for our main
app.


If other apps wants to present
the spoiler with their own design,
they can't.

It's stuck using the layout
from the original HTML. 


-- hr

The solution for this is to
separate the content from
its layout. 

That allows it to be saved
independently.

From there, other apps
can use the content
with their own designs.


-- hr

And, that brings us to neodoc.

-- hr


Neodoc consists of a file format,
a parser, and a template engine.



-- hr

The format is made up of sections
and attibutes.

-- hr

Sections start with two dashes
and a name followed by content.

-- hr

Each section maps to a template
that determines its output.


-- hr

Sections can also be 
wrappers with
explicit start and end tags.

This variation provides a
way to nest other sections.


-- hr

The built-in title template doesn't
provide a wrapper element.

But, we can add a custom template
that gives us a wrapper around
our nested content.



-- hr

Neodoc ships with several built-in
templates.

About half map directly to HTML elements.

The rest are quality of life improvements.

That includes the title section we've
been working with.

-- hr

But, it doesn't really make sense to
wrap our movie review in a title section.

Instead, we'll take our title section
and rename it to a movie review
to generate out output. 


-- hr

Neodoc doen's ship with a movie-review
template so it falls back to using
a default template that outputs
paragraphs tags.


-- hr

We can update the design by supplying
a custom template that provides
a movie review wrapper and changes
the title to a heading.



-- hr

Attributes add metadata
to sections.

Where sections start with
two dashes and a name,

attributes are two dashes
followed by a key value
pair.

-- hr

For example, if we have
a spoiler section, we can add
a summary attribute.

The value we give it becomes
the value of the summary
element in the output.



-- hr

And this gives us everything we need
to make a full example.

We'll create a movie section,

Give it directors, an image, and a
rating.

We'll follow that with our
baisc content, blockquote,
and spoiler. 


-- hr

Without providing it a template for
movie reviews, neodoc
uses fall backs to using the
default template.

It shows all our content, but
skips the attributes we
added to the move review
section.

It does, however, show the
update text for the spoiler.
That's because the summary
attribute is included in
the built-in template.



-- hr

Our final step is to provide
a template to create our own
design.

One that uses the values from
all our metadata. 


-- hr

But, we're not limited to a single
design.

Because Neodoc's content is separate
from any layout,

other applications can make
templates for their own designs. 



-- hr

In a world before the atmosphere,
embedding content in a layout didn't
matter much.

Corporate apps locked our content in
their systems. Other apps couldn't
get to it, so there was no
possiblity of design changes, regarless.

But, the atmosphere introduced a new
paragigm. One focused on giving us back
control of the things we make. One that lets
us use our content as we see fit.

It's a new way of thinking that
needs new tools to fully enable its
possiblities. And that's what
Neodoc aims to offer. 













-- hr


For example, Markdown
doesn't provide a native
way to create spoilers.

We can make one by embedding
HTML that we use in our main
app. 

Ideally, other applications
would be able to use the
same content, but with their own
designs.

Unfortunately, there's no practical way
to extract the content
from the HTML. 
So, the other apps end up stuck with
the same design. 


-- hr

The solution is to separate
the content from the layout
so it can be stored independently.

That way, when other apps
present the content, they can
apply their own designs. 


-- hr

And that leads us to Neodoc

-- hr

Neodoc consistes of a file format,
a parser, and a template engine.

-- hr

The format is made of
sections and attributes. 


-- hr

sections start with two dashes
and a name followed by content.

each section maps to a template
that produces its output.


-- hr

Sections can also be created
with start and end tags
that surround the content

which can include nesting
other sections.


-- hr

The default ``title`` template doesn't
change its output when sections are
nested,


but, we can apply a custom
template to create a wrapper
elemnet for our review. 


-- hr

Neodoc ships with several built in
templates.

About half map directly to HTML
element.

The rest are for quality of
life improvements. That
includes the ``title`` section
we've been using in our examples.

-- hr

It doesn't really make sense
to wrap our movie review in a
title section.

So, instead we'll take the
title section and rename
it to ``movie-review`` to
generate our output.

-- hr

When Neodoc encounters
a section it doesn't have
a template for, it falls
back to treating the content
as paragraphs.

That's what happens with our
movie review since it's
not one of the built in
templates. 







Neodoc doesn't ship with a
movie review template. 



























-- hr 


The Atmosphere is the collective name
for all the apps that 
run on the AT Proto protocol. 

The most famous of those
being bluesky. 

-- hr

The backbone of the atmosphere
is built with personal data
server for each user. 




-- h4

When you make content in an app,
it gets stored on your personal server.

On corporate social networks,
your content is locked down
so you can't use it anywhere
else. 


The Atmosphere is built
on the principal that you
can use your content in
whatever app you want. 




Corporate social networks
lock your content in their
systems so you can't use it
anywhere eles.

That's not how things work
in the Atmosphere. 





-- move

you can use your content in
any app you choose without
having to recreate it in each
one.















User's data is stored
on Personal Data Servers.

-- hr




-- hr

The system's designed so
you can move your data from
one Persoanl Data Server to
another with Apps automatically
connecting to the new location.


That great in and of itself.
Even better is that since
your data isn't trapped
behind a corporate wall-garden
other apps can connect
in and use the same data
for their content. 


-- hr


















-- hr


even better, other apps can make
their own templates to create
their own designs.


That ability is a prefect fit
with the atmosphere which is
all about giving us back
control of our content. 


-- hr

as i'm recording this, i'm about
to release the public beta of
neodoc. catch up with me
on bluesky if you're interested
in checking it out.

there's more to see including
how to use content as
a free form database.

I'll get into those in
future videos. For now,
thanks for watching and take care.



