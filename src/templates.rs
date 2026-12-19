pub struct Template {
    pub title: &'static str,
    pub author: &'static str,
    pub published: u16,
    pub text: &'static str,
}

const fn stevenson(title: &'static str, text: &'static str) -> Template {
    Template {
        title,
        author: "Robert Louis Stevenson",
        published: 1885,
        text,
    }
}

// Slot capitalization follows the source; articles are resolved after word selection.
pub const TEMPLATES: &[Template] = &[
    Template {
        title: "The Tyger (first two stanzas)",
        author: "William Blake",
        published: 1794,
        text: "{Noun} {noun}, {participle} {adjective},\n\
In the {noun:plural} of the {noun};\n\
What {adjective} {noun} or {noun},\n\
Could {verb:base} thy {adjective} {noun}?\n\n\
In what {adjective} {noun:plural} or {noun:plural}\n\
{Verb:past} the {noun} of thine {noun:plural}?\n\
On what {noun:plural} dare he {verb:base}?\n\
What the {noun}, dare {verb:base} the {noun}?\n",
    },
    Template {
        title: "I Wandered Lonely as a Cloud (first two stanzas)",
        author: "William Wordsworth",
        published: 1815,
        text: "I {verb:past} {adjective} as {article} {noun}\n\
That {verb:present} on {adjective} o'er {noun:plural} and {noun:plural},\n\
When all {adverb} I {verb:past} {article} {noun},\n\
{Article} {noun}, of {adjective} {noun:plural};\n\
Beside the {noun}, beneath the {noun:plural},\n\
{Participle} and {participle} in the {noun}.\n\n\
{Adjective} as the {noun:plural} that {verb:base}\n\
And {verb:base} on the {adjective} {noun},\n\
They {verb:past} in {article} {adjective} {noun}\n\
Along the {noun} of {article} {noun}:\n\
Ten thousand {verb:past} I at {article} {noun},\n\
{Participle} their {noun:plural} in {adjective} {noun}.\n",
    },
    Template {
        title: "Bed in Summer (first two stanzas)",
        author: "Robert Louis Stevenson",
        published: 1885,
        text: "In {noun} I {verb:base} up at {noun}\n\
And {verb:base} by {adjective} {noun}.\n\
In {noun}, {adverb} the other {noun},\n\
I have to {verb:base} to {noun} by {noun}.\n",
    },
    stevenson(
        "Bed in Summer (evening)",
        "I have to {verb:base} to {noun} and {verb:base}\n\
The {noun:plural} still {participle} on the {noun}.\n\
And does it not {verb:base} {adjective} to you,\n\
When all the {noun} is {adjective} and {adjective},\n\
To have to {verb:base} to {noun} by {noun}?",
    ),
    stevenson(
        "Young Night Thought (passing procession)",
        "All {noun}, {adjective}, and every {noun},\n\
When my {noun} {verb:present} out the {noun},\n\
I {verb:base} the {noun:plural} {participle} by,\n\
As {adjective} as {noun}, before my {noun}.\n\
At first they {verb:base} {adverb},\n\
And still beside them {adverb} I {verb:base}\n\
Until we {verb:base} the {noun} of {noun}.",
    ),
    stevenson(
        "Young Night Thought (the show)",
        "So {adjective} {article} {noun} was never {verb:past_participle}\n\
At the {adjective} {noun} on the {noun};\n\
For every {adjective} {noun} and {noun}\n\
Is {participle} in that {noun}.\n\
At first they {verb:base} {adverb},\n\
But still the {noun:plural} {verb:base},\n\
Until we {verb:base} the {noun} of {noun}.",
    ),
    stevenson(
        "Farewell to the Farm (departure)",
        "The {noun} is at the {noun} at last;\n\
The {adjective} {noun:plural}, {participle} {adverb},\n\
In the {noun} {verb:base} to everything.\n\
To {noun} and {noun}, {noun} and {noun},\n\
The {noun:plural} we {verb:past} upon,\n\
We {verb:base} to everything!",
    ),
    stevenson(
        "Farewell to the Farm (the turning road)",
        "And {verb:base} you {adverb},\n\
O {noun} at the {noun} {noun},\n\
O {noun} where the {noun:plural} {verb:base}!\n\
The {noun} {verb:present}, and off we {verb:base};\n\
The {noun:plural} and {noun:plural} {verb:base};\n\
{Adverb}, round the {adjective} {noun} we {verb:base}.",
    ),
    stevenson(
        "The Land of Counterpane (the bedside world)",
        "When I was {adjective} and {verb:past},\n\
I {verb:past} two {noun:plural} at my {noun},\n\
And all my {noun:plural} beside me {verb:past}\n\
To {verb:base} me {adjective} all the {noun}.\n\
And sometimes for {article} {noun} or so\n\
I {verb:past} my {adjective} {noun:plural} {verb:base},\n\
With {adjective} {noun:plural} and {noun:plural},\n\
Among the {noun:plural}, through the {noun:plural}.",
    ),
    stevenson(
        "The Land of Counterpane (the miniature city)",
        "And sometimes I {verb:past} my {noun:plural} in {noun:plural}\n\
All up and down among the {noun:plural},\n\
Or {verb:past} my {noun:plural} and {noun:plural} out,\n\
And {verb:past} {noun:plural} all about.\n\
I was the {noun}, {adjective} and {adjective},\n\
That {verb:present} upon the {noun}\n\
And {verb:present} before him the {adjective} {noun}.",
    ),
    stevenson(
        "Fairy Bread (the invitation)",
        "{Verb:base} up here, O {adjective} {noun:plural}!\n\
Here in my {adjective} {noun},\n\
You may {verb:base} on the {adjective} {noun}\n\
And the {noun} of {noun}.",
    ),
    stevenson(
        "Fairy Bread (the stories)",
        "Here in my {adjective} {noun},\n\
You may {verb:base} on the {adjective} {noun}\n\
And the {noun} of {noun}.\n\
And when you have {verb:past_participle} {adverb},\n\
{Adjective} {noun:plural} {verb:base} and {verb:base}.",
    ),
    stevenson(
        "Escape at Bedtime (the stars above)",
        "The {noun:plural} from the {noun} and {noun} {verb:past} out\n\
Through the {noun:plural} and the {noun:plural} and {noun:plural};\n\
And {adverb} and all {participle} about,\n\
There were thousands of millions of {noun:plural}.\n\
There never were such thousands of {noun:plural} on {article} {noun}\n\
As the {noun:plural} of the {noun:plural} that {verb:past} upon me,\n\
And that {verb:past} and {verb:past} in the {noun}.",
    ),
    stevenson(
        "Escape at Bedtime (the reflected sky)",
        "The {noun} and the {noun} and the {noun} and all,\n\
And the {noun} of the {noun},\n\
These {verb:past} in the {noun}, and the {noun} by the {noun}\n\
Would be half {adjective} of {noun:plural} and {noun:plural}.\n\
They {verb:past} me at last, and they {verb:past} me with {noun:plural};\n\
But the {noun} {verb:past} {participle} and {adjective} in my {noun:plural},\n\
And the {noun:plural} {participle} round in my {noun}.",
    ),
    stevenson(
        "A Good Play (building the ship)",
        "We {verb:past} {article} {noun} upon the {noun:plural},\n\
All {verb:past_participle} of the {noun:plural},\n\
And {verb:past} it {adjective} of {noun:plural}\n\
To {verb:base} {participle} on the {noun:plural}.\n\
We {verb:past} {article} {noun} and several {noun:plural},\n\
And {noun:plural} in the {noun:plural},\n\
Which was {adjective} for you and me.",
    ),
    stevenson(
        "A Good Play (the voyage)",
        "We {verb:past} {article} {noun} and several {noun:plural},\n\
And {noun:plural} in the {noun:plural};\n\
You {verb:past}, {verb:base} us also {verb:base}\n\
{Article} {noun} and {article} {noun} of {noun}.\n\
We {verb:past} along for {noun:plural} and {noun:plural},\n\
And {verb:past} the very {adjective} {noun:plural};\n\
But you {verb:past} out and {verb:past} your {noun},\n\
So there was no one {verb:past_participle} but me.",
    ),
    stevenson(
        "Where Go the Boats? (the river)",
        "{Adjective} is the {noun},\n\
{Adjective} is the {noun}.\n\
It {verb:present} along for ever,\n\
With {noun:plural} on either {noun}.",
    ),
    stevenson(
        "Where Go the Boats? (homeward)",
        "{Adjective} {noun:plural} are {participle},\n\
And {noun:plural} of mine are {participle};\n\
Where will all {verb:base} {adverb}?\n\
{Adverb} down the {noun},\n\
{Article} {noun} or more,\n\
Other {adjective} {noun:plural}\n\
Shall {verb:base} my {noun:plural} {adverb}.",
    ),
    stevenson(
        "The Hayloft (the harvest)",
        "Through all the {adjective} {noun},\n\
The {noun} {verb:past},\n\
Till the {participle} {noun:plural} {verb:past} {adverb}\n\
And {verb:past} it down to {verb:base}.\n\
These {adjective} and {adverb} {participle} {noun:plural}\n\
They {verb:past} in {noun:plural} {adverb};\n\
And they {verb:past} them here in {noun:plural}\n\
For {noun:plural} to {verb:base}.",
    ),
    stevenson(
        "The Hayloft (the miniature mountains)",
        "Here is the {noun}, {adjective} and {adjective};\n\
The {noun:plural} that in these {noun:plural} {verb:base}\n\
Are no more {adjective} than I!\n\
What {article} {noun} it is to {verb:base} there,\n\
With the {adjective}, the {adjective}, the {adjective} {noun},\n\
And the {adjective} {noun:plural} of {noun}!",
    ),
    stevenson(
        "Auntie's Skirts",
        "Whenever the {noun} {verb:present} around,\n\
The {noun:plural} {verb:base} {article} {adjective} {noun}.\n\
They {verb:base} behind her up the {noun},\n\
And {verb:base} after through the {noun}.",
    ),
    stevenson(
        "The Moon (the night watchers)",
        "The {noun} {verb:present} {article} {noun} like the {noun} in the {noun};\n\
She {verb:present} on {noun:plural} on the {noun},\n\
On {noun:plural} and {noun:plural} and {noun:plural},\n\
And {noun:plural} {participle} in the {noun:plural}.\n\
The {participle} {noun} and the {participle} {noun},\n\
The {participle} {noun} by the {noun} of the {noun},\n\
All {verb:base} to be out by the {noun} of the {noun}.",
    ),
    stevenson(
        "The Moon (the waking day)",
        "The {participle} {noun} and the {participle} {noun},\n\
The {participle} {noun} by the {noun} of the {noun},\n\
All {verb:base} to be out by the {noun} of the {noun}.\n\
But all of the {noun:plural} that {verb:base} to the {noun}\n\
{Verb:base} to be out of her {noun};\n\
And {noun:plural} and {noun:plural} {verb:base} their {noun:plural}\n\
Till up in the {noun} the {noun} shall {verb:base}.",
    ),
    stevenson(
        "The Cow (the friendly wanderer)",
        "The {adjective} {noun}, all {adjective} and {adjective},\n\
I {verb:base} with all my {noun};\n\
She {verb:present} me {article} {noun} with all her {noun}.\n\
She {verb:present} {participle} here and there,\n\
And yet she cannot {verb:base},\n\
All in the {adjective}, {adjective} {noun},\n\
The {adjective} {noun} of {noun}.",
    ),
    stevenson(
        "The Cow (the meadow)",
        "She {verb:present} {participle} here and there,\n\
And yet she cannot {verb:base},\n\
All in the {adjective}, {adjective} {noun}.\n\
And {verb:past_participle} by all the {noun:plural} that {verb:base}\n\
And {adjective} with all the {noun:plural},\n\
She {verb:present} among the {noun:plural}\n\
And {verb:present} the {adjective} {noun:plural}.",
    ),
    stevenson(
        "Foreign Lands (the climb)",
        "Up into the {noun},\n\
Who should {verb:base} but {adjective} me?\n\
I {verb:past} the {noun} with both my {noun:plural}\n\
And {verb:past} {adverb} on {adjective} {noun:plural}.",
    ),
    stevenson(
        "Foreign Lands (the neighboring garden)",
        "I {verb:past} the next {noun} {verb:base},\n\
{Verb:past_participle} with {noun:plural}, before my {noun},\n\
And many {adjective} {noun:plural} more\n\
That I had never {verb:past_participle} before.\n\
I {verb:past} the {participle} {noun} {verb:base}\n\
And be the {noun}'s {adjective} {noun};\n\
The {adjective} {noun:plural} {verb:base} up and down\n\
With {noun:plural} {participle} into {noun}.",
    ),
    stevenson(
        "Foreign Lands (the distant world)",
        "If I could {verb:base} {article} {adjective} {noun},\n\
I should {verb:base} to where the {adjective} {noun} {verb:present}\n\
Into the {noun} among the {noun:plural}.\n\
The {noun:plural} on either {noun}\n\
{Verb:base} {adverb} into {adjective} {noun},\n\
Where all the {noun:plural} {verb:base} at five,\n\
And all the {noun:plural} {verb:base} {adjective}.",
    ),
    stevenson(
        "At the Seaside",
        "When I was down beside the {noun},\n\
{Article} {adjective} {noun} they {verb:past} to me\n\
To {verb:base} the {adjective} {noun}.\n\
My {noun:plural} were {adjective} like {article} {noun};\n\
In every {noun} the {noun} {verb:past} up,\n\
Till it could {verb:base} no more.",
    ),
    stevenson(
        "The Land of Nod (the journey)",
        "From {noun} on through all the {noun},\n\
At {noun} among my {noun:plural} I {verb:base};\n\
But every {noun} I {verb:base} {adverb},\n\
{Adverb} into the {noun} of {noun}.\n\
All by myself I have to {verb:base},\n\
With none to {verb:base} me what to {verb:base},\n\
All {adverb} beside the {noun:plural}\n\
And up the {noun:plural} of {noun:plural}.",
    ),
    stevenson(
        "The Land of Nod (the return)",
        "The {adjective} {noun:plural} are there for me,\n\
Both {noun:plural} to {verb:base} and {noun:plural} to {verb:base},\n\
And many {adjective} {noun:plural} {adverb}\n\
Till {noun} in the {noun} of {noun}.\n\
{Verb:base} as I {verb:base} to {verb:base} the {noun},\n\
I never can {verb:base} back by {noun},\n\
Nor can {verb:base}, {adjective} and {adjective},\n\
The {adjective} {noun} that I {verb:base}.",
    ),
    stevenson(
        "Windy Nights (the passing rider)",
        "Whenever the {noun} and {noun:plural} are {verb:past_participle},\n\
Whenever the {noun} is {adjective},\n\
All {noun}, {adjective}, in the {adjective} and {adjective},\n\
{Article} {noun} {verb:present} {participle} by.\n\
{Adverb} in the {noun} when the {noun:plural} are out,\n\
Why does he {verb:base} and {verb:base} about?",
    ),
    stevenson(
        "Windy Nights (the returning rider)",
        "Whenever the {noun:plural} are {participle} {adverb},\n\
And {noun:plural} are {verb:past_participle} at {noun},\n\
By, on the {noun}, {adjective} and {adjective},\n\
By at the {noun} {verb:present} he.\n\
By at the {noun} he {verb:present}, and then\n\
By he {verb:present} back at the {noun} again.",
    ),
    stevenson(
        "Rain",
        "The {noun} is {participle} all around.\n\
It {verb:present} on {noun} and {noun},\n\
It {verb:present} on the {noun:plural} here,\n\
And on the {noun:plural} at {noun}.",
    ),
    stevenson(
        "My Shadow (the companion)",
        "I {verb:base} {article} {adjective} {noun} that {verb:present} in and out with me,\n\
And what can be the {noun} of him is more than I can {verb:base}.\n\
He is very, very like me, from the {noun:plural} up to the {noun};\n\
And I {verb:base} him {verb:base} before me,\n\
When I {verb:base} into my {noun}.",
    ),
    stevenson(
        "My Shadow (the changing size)",
        "The {adjective} {noun} about him is the {noun} he {verb:present} to {verb:base}.\n\
He sometimes {verb:present} up {adjective}, like {article} {noun},\n\
And he sometimes {verb:present} so {adjective}\n\
That there is none of him at all.",
    ),
    stevenson(
        "The Sun's Travels (the moving sun)",
        "The {noun} is not in {noun} when I,\n\
At {noun} upon my {noun}, {verb:base}.\n\
Still round the {noun} his {noun} he {verb:present},\n\
And {noun} after {noun} {verb:present}.",
    ),
    stevenson(
        "The Sun's Travels (the waking world)",
        "And when at {noun} I {verb:base} from {noun},\n\
{Noun} {verb:present} beyond the {adjective} {noun}.\n\
And all the {noun:plural} in the {noun}\n\
Are {participle} up and being {verb:past_participle}.",
    ),
    stevenson(
        "Looking-Glass River (the underwater wish)",
        "{Adverb} it {verb:present} upon its {noun},\n\
Here {article} {noun}, there {article} {noun}.\n\
With {participle} {noun:plural} and {adjective} {noun:plural},\n\
And {noun:plural} as {adjective} as {noun},\n\
How {article} {noun} {verb:present} to {verb:base} down there!",
    ),
    stevenson(
        "Looking-Glass River (the reflection)",
        "We can {verb:base} our {adjective} {noun:plural},\n\
{Participle} on the {verb:past_participle} {noun},\n\
Down in {adjective} {noun:plural},\n\
{Adjective} and very {adjective}.\n\
Then {article} {noun} or {noun},\n\
{Participle} and {participle},\n\
{Verb:present} in {article} {noun}\n\
And {verb:present} all out.",
    ),
    stevenson(
        "Looking-Glass River (the clearing water)",
        "{Verb:base} the {noun:plural} {verb:base} each other;\n\
All below {verb:present} as {adjective} as {noun},\n\
Just as if the {noun}\n\
Had {verb:past_participle} out the {noun}!\n\
{Verb:base} the {participle} {noun:plural} {verb:base};\n\
The {noun} and all in it\n\
Will {verb:base} by and by.",
    ),
    stevenson(
        "The Lamplighter (the evening arrival)",
        "My {noun} is {adverb} {adjective} and the {noun} has {verb:past_participle} the {noun};\n\
It is {article} {noun} to {verb:base} the {noun} to {verb:base} the {noun} {participle} by.\n\
For every {noun}, before you {verb:base} your {noun},\n\
With {noun} and with {noun}\n\
He {verb:present} {participle} up the {noun}.",
    ),
    stevenson(
        "The Lamplighter (the future helper)",
        "You would be {article} {noun} and I would {verb:base} to {noun};\n\
My {noun} is {article} {noun} and as {adjective} as he can be.\n\
But I, when I am {adjective} and can {verb:base} what I am to {verb:base},\n\
Will {verb:base} round at {noun} and {verb:base} the {noun:plural} with you!",
    ),
    stevenson(
        "The Lamplighter (the greeting)",
        "We are very {adjective}, with {article} {noun} before the {noun},\n\
And the {noun} {verb:present} to {verb:base} it\n\
As he {verb:present} so many more.\n\
Before you {verb:base} by with {noun} and with {noun},\n\
{Verb:base} {article} {adjective} {noun}\n\
And {verb:base} to him {adverb}!",
    ),
    stevenson(
        "Singing",
        "Of {adjective} {noun:plural} the {noun} {verb:present},\n\
And {noun:plural} among the {noun:plural};\n\
The {noun} {verb:present} of {noun:plural} and {noun:plural}\n\
In {noun:plural} upon the {noun:plural}.\n\
The {noun:plural} {verb:base} in the {noun},\n\
The {noun:plural} {verb:base} in the {noun};\n\
The {noun} with the {noun}\n\
Is {participle} in the {noun}.",
    ),
    stevenson(
        "Time to Rise",
        "{Article} {noun} with {article} {adjective} {noun}\n\
{Verb:past} up on the {noun},\n\
{Verb:past} its {participle} {noun} and {verb:past}.\n\
Are you {adjective}, you {adjective} {noun}?",
    ),
    stevenson(
        "Happy Thought",
        "The {noun} is so {adjective} with {article} {noun} of {noun:plural}.\n\
I am {adjective} we should all be as {adjective} as {noun:plural}.",
    ),
    stevenson(
        "My Shadow (the early morning)",
        "One {noun}, very {adverb}, before the {noun} was up,\n\
I {verb:past} and {verb:past} the {participle} {noun} on every {noun}.\n\
But my {adjective}, {adjective} {noun}, like {article} {adjective} {noun},\n\
Had {verb:past_participle} at {noun} behind me\n\
And was {adverb} {participle} in {noun}.",
    ),
    stevenson(
        "The Land of Nod (the dream landscape)",
        "All by myself I have to {verb:base},\n\
With none to {verb:base} me what to {verb:base},\n\
All {adverb} beside the {noun:plural}\n\
And up the {noun:plural} of {noun:plural}.\n\
The {adjective} {noun:plural} are there for me,\n\
Both {noun:plural} to {verb:base} and {noun:plural} to {verb:base},\n\
And many {adjective} {noun:plural} {adverb}\n\
Till {noun} in the {noun} of {noun}.",
    ),
    stevenson(
        "Foreign Lands (the higher view)",
        "I {verb:past} the {participle} {noun} {verb:base}\n\
And be the {noun}'s {adjective} {noun};\n\
The {adjective} {noun:plural} {verb:base} up and down\n\
With {noun:plural} {participle} into {noun}.\n\
If I could {verb:base} {article} {adjective} {noun},\n\
I should {verb:base} to where the {adjective} {noun} {verb:present}\n\
Into the {noun} among the {noun:plural}.",
    ),
];
