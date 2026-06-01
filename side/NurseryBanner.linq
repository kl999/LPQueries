<Query Kind="Program">
  <Namespace>Microsoft.Extensions.Configuration</Namespace>
  <Namespace>System.Text.Json</Namespace>
  <Namespace>System.Text.Json.Nodes</Namespace>
  <Namespace>System.Text.Json.Serialization</Namespace>
  <Namespace>System.Threading.Tasks</Namespace>
  <IncludeAspNet>true</IncludeAspNet>
</Query>

// https://vorpus.org/blog/notes-on-structured-concurrency-or-go-statement-considered-harmful/
void Main()
{
	var resultLockTest = new List<int>();
	var rand = new Random();
	
	try
	{
		using (var banner = new Banner())
		{
			banner.Add(() => Console.WriteLine("HelloWorld"));
			banner.Add(() => throw new ApplicationException("Oh no!"));
			banner.Add((cancelToken, lockSource) =>
			{
				for(int i = 0; i < 5; i++)
				{
					Task.Delay(100 + rand.Next(2)).Wait();
					
					using(lockSource.GetLockObject())
					{
						resultLockTest.Add(i);
					}
				}
			});
			banner.Add((cancelToken, lockSource) =>
			{
				for(int i = 10; i >= 5; i--)
				{
					Task.Delay(100 + rand.Next(5)).Wait();
					
					using(lockSource.GetLockObject())
					{
						resultLockTest.Add(i);
					}
				}
			});
		}
	}
	catch(Exception ex)
	{
		ex.Dump("All the errors!");
	}
	
	resultLockTest.Dump("resultLockTest");
}

class Banner : IDisposable
{
	private List<Task> tasks = new();
	private CancellationTokenSource cancelSource = new();
	private LockSource lockSource = new();
	
	public void Add(Task task)
	{
		tasks.Add(task);
	}
	
	public Task Add(Action action)
	{
		var task = Task.Run(action, cancelSource.Token);
		Add(task);
		
		return task;
	}
	
	public Task Add(Action<CancellationToken, LockSource> action)
	{
		var task = Task.Run(() => action(cancelSource.Token, lockSource), cancelSource.Token);
		Add(task);
		
		return task;
	}
	
	public Task<T> Add<T>(Func<CancellationToken, LockSource, T> func)
	{
		var task = Task.Run(() => func(cancelSource.Token, lockSource), cancelSource.Token);
		Add(task);
		
		return task;
	}
	
	public void Cancel()
	{
		cancelSource.Cancel();
	}
	
	public void Unwind()
	{
		Task.WaitAll(tasks);
	}
	
	public void Dispose()
	{
		Unwind();
	}
}

class LockSource
{
	private object objectToLock = new();
	
	public LockObject GetLockObject() => new LockObject(objectToLock);
}

class LockObject : IDisposable
{
	object objectToLockRef;
	public LockObject(object objectToLock)
	{
		Monitor.Enter(objectToLock);
		objectToLockRef = objectToLock;
	}
	
	public void Dispose()
	{
		Monitor.Exit(objectToLockRef);
	}
}
