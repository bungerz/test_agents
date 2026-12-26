# Everything given to people in the laboratory

The rule: whatever people are given is kept small and in the open. Here it is, also the parts that are easy to overlook.

## 30 numbers with a name

They stand in [`ways/src/given.rs`](../../ways/src/given.rs), each with its reason, and a test counts them. (The five needs of a body count as one there; they are five numbers.) They say how long a season is, how much a head holds, how strong hunger, pain, tiredness, closeness and anger feel, how fast one learns, how different people are born, and how often people are born and die.

## What a body can do

Thirteen deeds: fetch, work on something, lay into the ground, pick up, give, take, strike, say of somebody that they are something, or no longer are, show, write, read, go away. What comes of them is nature's business.

## How a mind works

- It knows a limited number of **ways** and does whichever looks best for an hour. That is the only decision in the program (`choose`).
- It judges a thing by what it does for the body and by what it led to. It judges a way by how much better it was than the next best.
- It cares for others: most for mother and child, some for those it has lived with for long, and the other way round for those it is angry with.
- It minds when others are angry with it. It gets angry when robbed, struck or left standing.
- Before asking somebody it puts itself in their place.
- It weighs hopes by how earlier hopes came true.
- It wants what it would need for something good.
- Out of curiosity it changes a way (a mistake, two joined, a job split, another "who"), or takes two things in its hands and sees what comes of it.

## What people know at the start of an invented world

To fetch each thing that lies around, and "give whatever helps most to somebody of the camp". **The second one is a big gift.** It is the agreed start, a camp that shares. The comparison "everybody starts alone" shows what it is worth.

## Numbers without a name

About twenty small ones stand in the code itself (`world.rs`, `person.rs`, `mind.rs`, `change.rs`). They are given just as much as the thirty:

- **hours of deeds:** giving 0.03, a mark 0.03, picking up 0.05, laying 0.1, striking 0.1, taking 0.3, showing 0.3, writing 1, reading 0.1 for each step, a failed try 0.3;
- **dealing with others:** turning to the same person as last time with a chance of 0.7; looking in another camp with a chance of 0.5; a refusal makes a third as angry as being robbed; being given something makes one like the other by 0.1; liking and anger fade by 3% a season; "people like us" means that half or three quarters of their ways are known to me;
- **force:** a weapon makes up to four times as strong; the other hits back with a chance of up to one half;
- **memory:** what others did to me is put down to what I did with them within the last four seasons; two people of the camp see each scene, three see what follows from it;
- **curiosity:** how often each kind of change is tried; three tries in ten are one thing alone, the rest two together.

None of them says what people should do. But some of them matter a lot. How force works is one: see the results on robbery.

## Rules of mine that I found and took out while building

- What somebody held went to their relatives when they died. That is a rule about inheritance. Now it lies there, and whoever comes can pick it up.
- Only the one who had sown could pick the grain. That is a rule about property. Now anybody can, and the other may be angry.
